# ADR-03: external STT models are probed, never pinned

Dan's ruling, verbatim (2027-01-01): *"You can't pin the models on an external service, IDIOT."* and *"Just because you can't PIN a model on an external service doesn't mean you can't probe to list them."*

Utter never pins a served model name to an external service — a pin is a claim about someone else's state and goes stale the moment the service changes. The leg **probes** instead: `GET {base_url}/v1/models` enumerates what the service actually serves, and the request names a model drawn from that probed list. Utter's config may carry a preference, but a preference is honoured only if it appears in the probe; a preference that does not resolve is a loud line, never a silent fall-back (design-doc law: a failing external leg is loud). Probing is not a runtime fetch of vendored content — it is discovery of a live service's own surface, and it is owed at smoke before any external-STT verdict row.

Measured served set at the ruling (data, not law — the service may change): `GET http://127.0.0.1:8000/v1/models` on the `speaches` container (`ghcr.io/speaches-ai/speaches:0.9.0-rc.3-cuda`) returned `Systran/faster-whisper-medium` (`task=automatic-speech-recognition`) and `silero_vad_v5` (`task=voice-activity-detection`). Utter invokes the service; it does not claim CPU on that leg (U-11).

Closes **U-04**: the pin-vs-config question retires with the ruling — probe the list, name a model from it, no pin ever.
