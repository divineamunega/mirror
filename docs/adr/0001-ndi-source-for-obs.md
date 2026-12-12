# 1. Mirror is an NDI source for OBS

Status: accepted

## Context

The church projects through OBS: OBS already drives the projectors, the
stream and the videos. The old setup sent verses from a Python Bible Projector
to OBS through a browser source and MediaMTX over Wi-Fi, so every hop
(the browser, the media server, the network) was a way for verses to stop
showing. A web page served to TVs was tried too, and dropped for the same
reason.

## Decision

Mirror draws verses itself and sends them as an NDI source on the same
machine as OBS (OBS reads it with DistroAV). Where there's OBS, it drives the
screens; Mirror can also fill a display itself (see 0008). Full-screen images
and flyers live in OBS, not Mirror.

## Consequences

- Mirror runs no network service: nothing to secure, nothing for Wi-Fi to
  break.
- The NDI runtime is loaded at run time, not linked, so Mirror starts without
  it and tells the operator to install it (see 0003's output link machine).
