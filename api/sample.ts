// POST /api/sample — one short TTS voice sample for the voice picker.
//
// The browser page (ui/app/live-voice-chat.html) calls this with a voice
// name; the function asks Gemini's TTS model to say one sentence in that
// voice and returns only the base64 audio + mime type. The master API key
// never leaves this function and is never logged.
//
// Server env var required: GEMINI_API_KEY (free Gemini API key, no billing).
// If it is not set, this answers 503; the page shows a short error in the
// voice modal instead of breaking the live session.
//
// Vercel Node Serverless Function (zero dependencies, global fetch).

const GOOGLE_TTS_URL =
  "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash-preview-tts:generateContent";

// The same 30 voices Google publishes for Gemini Live (gemini-4-live),
// kept in sync with the VOICES list in ui/app/live-voice-chat.html.
const ALLOWED_VOICES = [
  "Zephyr", "Puck", "Charon", "Kore", "Fenrir", "Leda", "Orus", "Aoede",
  "Callirrhoe", "Autonoe", "Enceladus", "Iapetus", "Umbriel", "Algieba",
  "Despina", "Erinome", "Algenib", "Rasalgethi", "Laomedeia", "Achernar",
  "Alnilam", "Schedar", "Gacrux", "Pulcherrima", "Achird",
  "Zubenelgenubi", "Vindemiatrix", "Sadachbia", "Sadaltager", "Sulafat",
];

function json(res, status, body) {
  res.status(status);
  res.setHeader("Content-Type", "application/json");
  res.setHeader("Cache-Control", "no-store");
  res.end(JSON.stringify(body));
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
  const voiceName = body && typeof body.voiceName === "string" ? body.voiceName : "";
  if (ALLOWED_VOICES.indexOf(voiceName) === -1) {
    return json(res, 400, { error: "Unknown voice name." });
  }

  let googleRes;
  try {
    googleRes = await fetch(GOOGLE_TTS_URL, {
      method: "POST",
      headers: {
        "x-goog-api-key": apiKey,
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        contents: [
          {
            parts: [
              {
                text:
                  "Hi, I'm " + voiceName + ". This is a quick voice test.",
              },
            ],
          },
        ],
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
      error: "Could not reach Google for a voice sample. Try again.",
    });
  }

  let data = null;
  try {
    data = await googleRes.json();
  } catch (e) {
    // Non-JSON reply from Google; fall through to the status check below.
  }

  if (!googleRes.ok) {
    const detail =
      data && data.error && typeof data.error.message === "string"
        ? data.error.message.slice(0, 200)
        : "HTTP " + googleRes.status;
    return json(res, 502, { error: "Voice sample failed: " + detail });
  }

  let part = null;
  try {
    part = data.candidates[0].content.parts[0];
  } catch (e) {
    part = null;
  }
  const inline = part && part.inlineData;
  if (!inline || typeof inline.data !== "string" || !inline.data) {
    return json(res, 502, {
      error: "Google did not return sample audio. Try again.",
    });
  }

  // Only the audio bytes + mime type go back to the browser. Never the key.
  return json(res, 200, {
    audio: inline.data,
    mimeType:
      typeof inline.mimeType === "string" && inline.mimeType
        ? inline.mimeType
        : "audio/wav",
  });
}
