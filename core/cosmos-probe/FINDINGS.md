# Cosmos3 Nano free-access probe — findings

Date: Dec 5, 2026. Probe agent, Mews2 model roster (video slot).
Method: NVIDIA's own sources only (build.nvidia.com, docs.nvidia.com, catalog.ngc.nvidia.com,
api.ngc.nvidia.com). Docs and catalog research only. No NVIDIA API key exists for Mews2 yet and
none was supplied, so no live API call was made. Nothing here is a live verification.

## Verdict

**CONFIRMED FREE with the same key — on NVIDIA's own catalog and docs — with one live-access caveat.**

Cosmos3 Nano (`nvidia/cosmos3-nano`) carries NVIDIA's "Free Endpoint" label in the NGC catalog,
the same mark that defines free access for the chat models, and NVIDIA's own auth docs say the
single `nvapi-` key from build.nvidia.com authorizes HTTP calls to both
`integrate.api.nvidia.com` (chat models) and `ai.api.nvidia.com` (the Cosmos hosted route).
No separate deployment, paid tier, or different credential is required by any NVIDIA source found.

Caveat: real-world reports from Oct 2026 show the published hosted route returning HTTP 404 for
some free accounts, apparently preview-gating or a missing org permission. The endpoint is live
today (12,294 hosted invocations last month per the catalog), but the final proof is one live call
with Freddy's free key once it exists. See "What would settle it" below.

## Evidence

### 1. NGC catalog: "Free Endpoint" label, live, public

Source: https://api.ngc.nvidia.com/v2/search/catalog/resources/ENDPOINT?q=%7B%22filters%22%3A%5B%7B%22field%22%3A%22label%22%2C%22value%22%3A%22nim_type_preview%22%7D%5D%2C%22page%22%3A0%2C%22pageSize%22%3A100%2C%22query%22%3A%22cosmos3%22%7D
(fetched Dec 5, 2026; the catalog search API with the `nim_type_preview` free-endpoint filter,
query `cosmos3`, no key needed)

What it returns for resource `qc69jvmznzxy/cosmos3-nano`:
- Labels include `"Free Endpoint"` (in the general labels list, alongside `nim_type_preview`,
  `nim_type_run_anywhere`, `image generation`, `video-to-world`, `text-to-world`).
- `"isPublic": true`, `"guestAccess": true`.
- Attributes: `"AVAILABLE": "true"`, `"PREVIEW": "true"`,
  `"lastMonthApiInvocationCount": "12294"` (12,294 hosted invocations in the last month).
- Description: "Generates images, videos and action predictions from text, visual inputs and
  spatial controls, with mandatory input screening and visual SynthID watermarking."

This is the exact same "Free Endpoint" mark the free chat models (Nemotron 3.5 Lightning, etc.)
carry in this catalog. The endpoint is live and being invoked, not a dead listing.

### 2. The same nvapi- key authorizes ai.api.nvidia.com

Source: https://docs.nvidia.com/nemo/retriever/latest/extraction/ngc-api-key/
(NVIDIA docs, NeMo Retriever, "Authentication and API keys")

What it says: "`NVIDIA_API_KEY` — Authorizes HTTP calls to NVIDIA-hosted NIMs (for example
`ai.api.nvidia.com` and `integrate.api.nvidia.com`). Obtain this key from build.nvidia.com.
Keys typically start with `nvapi-`." It also states the `NVIDIA_API_KEY` is NOT the same string
as the NGC personal key used for Helm / `nvcr.io` container pulls — do not substitute one for the
other. The key Mews2 needs is the build.nvidia.com `nvapi-` key, which is the same key the chat
models use.

Corroborated by NVIDIA's Generative AI Examples docs:
Source: https://nvidia.github.io/GenerativeAIExamples/0.7.0/api-catalog.html
What it says: "You can use different model API endpoints with the same API key."

### 3. All build.nvidia.com models are free to prototype; 40 RPM for most models

Source: https://build.nvidia.com/nvidia/cosmos3-nano/deploy (FAQ on the Cosmos3 Nano page,
read via search snippet Dec 5, 2026; the page itself is JS-heavy and rendered no text on fetch)

What it says:
- "Are all models free to use? All models on build.nvidia.com are free to prototype with. Once
  you hit rate limits, see the Deploy section to use partner endpoints or deploy a NIM locally."
- "How many requests can I make? The free tier runs on rate limits — up to 40 requests per
  minute (RPM) for most models, with no per-token billing. Your personal rate limit is shown in
  the top-right of the dashboard."

No Cosmos-specific rate limit is published in any first-party source found. "Up to 40 RPM for
most models" is the only number. Do NOT assume video shares the chat models' 40 RPM budget or
that it has its own 40 RPM; the budget relationship between the Cosmos endpoint and the chat
endpoint is unpublished.

### 4. Hosted route and terms (model card)

Source: https://build.nvidia.com/nvidia/cosmos3-nano/modelcard

What it says:
- "The hosted API route is `POST /v1/cosmos/nvidia/cosmos3-nano` on `https://ai.api.nvidia.com`.
  Use the invocation URL and credentials supplied with your deployment. A directly deployed NIM
  serves `POST /v1/infer`."
- "This hosted trial is governed by the NVIDIA API Trial Terms of Service."
- Modes: `text2image` (JPEG in `b64_image`), `text2video` (MP4 in `b64_video`),
  `image2video`, `video2video`, plus action modes. Defaults for text2video: 720p, 189 frames,
  35 steps, 24 fps (about 8 seconds). Returned videos use a VP9 track in an MP4 container.
- "Returned images and videos carry a SynthID watermark." Input media undergoes mandatory
  screening. "Generation can contain temporal inconsistencies, unstable motion, imprecise physical
  interactions, and action-state drift. The model is not a physics simulator."
- "Model-level materials do not specify hosted API latency or availability guarantees."

Note the ambiguous line: "Use the invocation URL and credentials supplied with your deployment."
On its own that does not say "your free nvapi key." It is the catalog label (evidence 1) plus
the auth docs (evidence 2) that establish the free key works, not this line.

### 5. System card: managed Preview API endpoint

Source: https://build.nvidia.com/nvidia/cosmos3-nano/systemcard

What it says: "Cosmos3 Nano is hosted by NVIDIA in the API Catalog as a managed Preview API
endpoint. NVIDIA manages infrastructure, model deployment, and service-level controls such as
authentication, monitoring, and rate limiting." And: "This trial service is governed by the
NVIDIA API Trial Terms of Service."

Preview, not GA. Trial terms, prototyping only — same posture as the chat models on the free tier.

### 6. NGC container page: self-host route is a different thing

Source: https://catalog.ngc.nvidia.com/orgs/nim/nvidia/containers/cosmos3/

What it says: the Cosmos3 NIM is a downloadable container (`nvcr.io/nim/nvidia/cosmos3:2.2.0`),
pulled with an NGC API key and run on your own GPU (Generator Nano needs 31–58 GiB GPU memory
per device). That is the self-hosted deployment path, NOT the free hosted endpoint. Do not
confuse the two: the free path is the hosted Preview API endpoint in evidence 1–5, which needs
no GPU and no NGC key.

## Counter-evidence / live-access caveat

Source: https://forums.developer.nvidia.com/t/404-error-missing-api-endpoint-code-for-cosmos3-nano-on-build-nvidia-com/372044/11
(NVIDIA Developer Forums, Oct 2026)

What it says: a user with a verified free NVIDIA Developer account and API key reported that
the same key listed models at `GET https://integrate.api.nvidia.com/v1/models` (HTTP 200) and
got a real Nemotron response, but `POST https://ai.api.nvidia.com/v1/cosmos/nvidia/cosmos3-nano`
returned HTTP 404 ("404 page not found"). The model page showed it as a free hosted endpoint but
with no API code snippet and no "Try it" option. Another user reported the same. A suggested
cause in the thread: the "Public API Endpoints" permission not enabled on the org.

A June 2026 research note (third party, RaaSaaR-org/robot-management-system, RES-001.md) also
recorded: "build.nvidia.com hosts it but is preview-gated (our key 404s until enabled
in-browser)."

Interpretation: as of Oct 2026, the hosted Cosmos route was not live for every free account even
though the catalog marked it free. The catalog data pulled today (Dec 5, 2026) shows the endpoint
AVAILABLE with 12,294 invocations last month, so it is live now — but whether a fresh free key
works on first call without an in-browser enablement step or org permission is NOT established by
docs alone. This is the one remaining unknown, and it can only be settled by a live call.

## What would settle it

One live call, once Freddy's free NVIDIA API key exists (no key exists for Mews2 yet):

1. `POST https://ai.api.nvidia.com/v1/cosmos/nvidia/cosmos3-nano` with
   `Authorization: Bearer <nvapi-key>`, body `{"model_mode": "text2video", "prompt": "a short
   test prompt"}` at the smallest settings (480p tier, 25 frames).
2. A 200 with `b64_video` in the response settles it: free with the same key, build the client.
3. A 404 means preview-gating or a missing org permission: check the build.nvidia.com model page
   while signed in (enable / "Try it" in-browser) and the org's "Public API Endpoints"
   permission, then retry once. If it still 404s, the hosted free route is not usable for this
   account and the video slot needs a different model or a paid/deploy path, on Freddy's word.

Do NOT build the Cosmos client before that live call returns 200. The client design is already
known (async, long-running generation, base64 MP4 out, separate from the chat client), but
building against an endpoint the account cannot reach would be wasted work.

## Side note: Reasoner deprecation

The same catalog query returned `cosmos3-nano-reasoner` with an attribute
`"DEPRECATION": "12/13/2026"`. The Reasoner (video understanding) endpoint is deprecated
Dec 13, 2026. That is not Mews2's video slot (vision is Nemotron 3.5 Super VL) and not the
Generator, but do not build anything against `cosmos3-nano-reasoner`.

## Implications for Mews2

- Video slot stays Cosmos3 Nano, status: free confirmed by catalog + docs, live access to be
  proven by one call once the key exists.
- The Cosmos client is a separate module from the chat client: different host
  (`ai.api.nvidia.com` vs `integrate.api.nvidia.com`), different route, non-chat request shape,
  long-running generation with polling/timeout handling, base64 MP4 response. It still sits
  behind the stop token (checked before dispatch) and a limiter — but its rate limit is
  unpublished, so do not assume it shares the chat 40 RPM; record whatever the live call shows.
- Trial terms: prototyping/testing only, same as the chat models. No production use on the free
  tier.
- Fit caveat stands: Cosmos is a world-simulation model for robotics/driving scenes, not
  creative video. Watermarked (SynthID), screened inputs, temporal inconsistencies expected.
