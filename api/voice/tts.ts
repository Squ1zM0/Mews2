// POST /api/voice/tts — Reader View TTS broker for the /swarm live chat.
//
// The browser page (ui/app/swarm.html) calls this with one message's
// text and its author's dedicated voice; the function asks Gemini's
// TTS model to read it aloud and returns only the base64 audio +
// mime type. The master API key never leaves this function and is
// never logged. The page never holds the key.
//
// Server env var required: GEMINI_API_KEY (free Gemini API key, no
// billing). If it is not set, this answers 503; the page shows a
// short error and Reader View stops instead of breaking the chat.
//
// Rate limit — measured, not assumed (Dec 8, 2026, against the same
// key): every voice ID returns 200 one at a time, but 5 concurrent
// TTS calls hit Google's free-tier 429 on 3 of 5. So this broker
// NEVER blasts. It retries a 429 at most twice more, waiting
// server-side (800ms, then 1600ms, plus any Retry-After Google
// sends), and the client queues one message at a time, turn-paced.
// The retry budget is deliberately bounded so the whole call stays
// inside the Vercel Hobby 10-second Node limit; if the quota is
// still exhausted after the retries, this answers 429 with a
// retryAfterMs and the client waits instead of hammering Google.
// There is no in-process queue across invocations — serverless
// functions are stateless — so the queue lives on the client and the
// retry lives here. Do not "fix" a 429 by firing more calls.
//
// Text limit: Gemini TTS takes at most 4,000 bytes of text per call,
// so this broker accepts at most 3,800 bytes and answers 400 above
// that. The client splits a longer message into sentence-boundary
// chunks of <=3,800 bytes and calls this once per chunk, in order —
// the audio still reads the FULL text, even when the display is
// collapsed.
//
// Vercel Node Serverless Function (zero dependencies, global fetch).

const GOOGLE_TTS_URL =
  "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash-preview-tts:generateContent";

// The same 30 voices Google publishes for Gemini Live (gemini-4-live),
// kept in sync with the VOICES list in ui/app/live-voice-chat.html
// and with api/sample.ts.
const ALLOWED_VOICES = [
  "Zephyr", "Puck", "Charon", "Kore", "Fenrir", "Leda", "Orus", "Aoede",
  "Callirrhoe", "Autonoe", "Enceladus", "Iapetus", "Umbriel", "Algieba",
  "Despina", "Erinome", "Algenib", "Rasalgethi", "Laomedeia", "Achernar",
  "Alnilam", "Schedar", "Gacrux", "Pulcherrima", "Achird",
  "Zubenelgenubi", "Vindemiatrix", "Sadachbia", "Sadaltager", "Sulafat",
];

const MAX_TEXT_BYTES = 3800;
const MAX_ATTEMPTS = 3; // 1 try + 2 retries on 429 only
const RETRY_WAIT_MS = [800, 1600];

function json(res, status, body) {
  res.status(status);
  res.setHeader("Content-Type", "application/json");
  res.setHeader("Cache-Control", "no-store");
  res.end(JSON.stringify(body));
}

function sleep(ms) {
  return new Promise(function (resolve) {
    setTimeout(resolve, ms);
  });
}

function wavWrap(pcm) {
  if (pcm.length >= 12 && pcm.slice(0, 4).toString("ascii") === "RIFF") {
    return { audioB64: pcm.toString("base64"), mimeType: "audio/wav" };
  }
  // Google's TTS returns raw 24 kHz mono 16-bit PCM (mimeType
  // "audio/L16;codec=pcm;rate=24000"), which Safari's <audio> element
  // cannot play from a data URL. Wrap it in a 44-byte WAV header so
  // the browser can play it as audio/wav. Same wrap as api/sample.ts.
  const header = Buffer.alloc(44);
  header.write("RIFF", 0, "ascii");
  header.writeUInt32LE(36 + pcm.length, 4);
  header.write("WAVE", 8, "ascii");
  header.write("fmt ", 12, "ascii");
  header.writeUInt32LE(16, 16);
  header.writeUInt16LE(1, 20); // PCM
  header.writeUInt16LE(1, 22); // mono
  header.writeUInt32LE(24000, 24);
  header.writeUInt32LE(48000, 28); // byte rate
  header.writeUInt16LE(2, 32); // block align
  header.writeUInt16LE(16, 34); // bits per sample
  header.write("data", 36, "ascii");
  header.writeUInt32LE(pcm.length, 40);
  return {
    audioB64: Buffer.concat([header, pcm]).toString("base64"),
    mimeType: "audio/wav",
  };
}

export default async function handler(req, res) {
  if (req.method !== "POST") {
    res.setHeader("Allow", "POST");
    return json(res, 405, { error: "method not allowed" });
  }

  const apiKey = process.env.GEMINI_API_KEY;
  if (!apiKey) {
    return json(res, 503, {
      error:
        "GEMINI_API_KEY is not set on the server. Set a free Gemini API key as GEMINI_API_KEY in the Vercel project environment variables, redeploy, then try again.",
      setup: true,
    });
  }

  let body = req.body;
  if (typeof body === "string") {
    try {
      body = JSON.parse(body);
    } catch (e) {
      return json(res, 400, { error: "Invalid JSON body." });
    }
  }
  const text = body && typeof body.text === "string" ? body.text : "";
  const voiceName =
    body && typeof body.voiceName === "string" ? body.voiceName : "";
  if (!text.trim()) {
    return json(res, 400, { error: "text is required." });
  }
  if (Buffer.byteLength(text, "utf8") > MAX_TEXT_BYTES) {
    return json(res, 400, {
      error:
        "text_too_long: split into chunks of at most " +
        MAX_TEXT_BYTES +
        " bytes and call once per chunk, in order.",
    });
  }
  if (ALLOWED_VOICES.indexOf(voiceName) === -1) {
    return json(res, 400, { error: "Unknown voice name." });
  }

  let lastDetail = "Google did not return audio.";
  let lastRetryAfterMs = 0;
  for (let attempt = 0; attempt < MAX_ATTEMPTS; attempt++) {
    let googleRes;
    try {
      googleRes = await fetch(GOOGLE_TTS_URL, {
        method: "POST",
        headers: {
          "x-goog-api-key": apiKey,
          "Content-Type": "application/json",
        },
        body: JSON.stringify({
          contents: [{ parts: [{ text: text }] }],
          generationConfig: {
            responseModalities: ["AUDIO"],
            speechConfig: {
              voiceConfig: {
                prebuiltVoiceConfig: { voiceName: voiceName },
              },
            },
          },
        }),
      });
    } catch (e) {
      return json(res, 502, {
        error: "Could not reach Google for speech. Try again.",
      });
    }

    let data = null;
    try {
      data = await googleRes.json();
    } catch (e) {
      // Non-JSON reply from Google; fall through to the status check.
    }

    if (googleRes.ok) {
      let part = null;
      try {
        part = data.candidates[0].content.parts[0];
      } catch (e) {
        part = null;
      }
      const inline = part && part.inlineData;
      if (!inline || typeof inline.data !== "string" || !inline.data) {
        return json(res, 502, { error: "Google did not return audio." });
      }
      const wrapped = wavWrap(Buffer.from(inline.data, "base64"));
      return json(res, 200, {
        audio: wrapped.audioB64,
        mimeType: wrapped.mimeType,
      });
    }

    // Not OK. Only 429 gets a retry; anything else is final.
    lastDetail =
      data && data.error && typeof data.error.message === "string"
        ? data.error.message.slice(0, 200)
        : "HTTP " + googleRes.status;
    if (googleRes.status !== 429 || attempt === MAX_ATTEMPTS - 1) {
      const status = googleRes.status === 429 ? 429 : 502;
      const out = { error: "Speech failed: " + lastDetail };
      if (status === 429) {
        out.retryAfterMs = lastRetryAfterMs || RETRY_WAIT_MS[attempt] || 2000;
      }
      return json(res, status, out);
    }
    // 429 with retries left: wait, honouring Retry-After when present.
    let waitMs = RETRY_WAIT_MS[attempt] || 2000;
    try {
      const ra = googleRes.headers && googleRes.headers.get("retry-after");
      if (ra) {
        const secs = parseFloat(ra);
        if (!isNaN(secs) && secs > 0) waitMs = Math.min(secs * 1000, 5000);
      }
    } catch (e) {
      // Ignore header parse failures; the backoff still applies.
    }
    lastRetryAfterMs = waitMs;
    await sleep(waitMs);
  }

  return json(res, 502, { error: "Speech failed: " + lastDetail });
}
