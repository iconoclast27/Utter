# ADR-01: push-to-talk is a press-toggle (both DEs)

Dan's act, verbatim (2026-12-31): *"So it's a toggle. Don't gate everything at every millimeter step, get to work."*

Consequence: the shipped push-to-talk shape is **press-toggle** everywhere — first press starts the recording, a second press stops it; auto-repeat (key held down firing at the DE's repeat rate) is suppressed by ignoring presses within ~300 ms of a state flip. Hold-`F9`/release-end via `XGrabKey` is retired as a shipped shape; the U-05 Xlib receipt stays as measured world data (it records that a release event IS expressible on the laptop's X11 session, should a later act want it).

Closes U-06's design question with a ruling: the desktop leg no longer awaits whether Plasma fires release events.
