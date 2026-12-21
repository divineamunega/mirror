# Getting verses into your software

Mirror sends each verse as an **NDI source**: live video over the church's
network, named "Mirror". NDI is a standard, not an OBS feature, so anything
that receives NDI can take it: OBS, vMix, ProPresenter, Wirecast, Resolume,
TriCaster and others, on the same computer as Mirror or another one on the
same network.

```mermaid
flowchart LR
    M["Mirror<br/>(NDI source “Mirror”)"] -- network --> O[OBS]
    M -- network --> V[vMix]
    M -- network --> P[ProPresenter]
    O --> S[Projectors and stream]
    V --> S
    P --> S
```

Several programs can take Mirror at once. Each one counts as a receiver in
Mirror's strip.

## Pick your guide

| You use | Read | Takes |
| --- | --- | --- |
| OBS Studio | [Set up OBS](obs-setup.md) | five minutes |
| vMix | [Set up vMix](vmix-setup.md) | five minutes |
| ProPresenter 7 | [Set up ProPresenter](propresenter-setup.md) | five minutes |
| Anything else | find "add NDI source" in its help, then pick **Mirror** | |

Every guide starts the same way: install [NDI Tools](https://ndi.video/tools/)
on the computer running Mirror, start Mirror, and check its strip.

## What Mirror's strip says

The strip at the bottom right of Mirror's window says whether anything is
receiving the verses.

| Mirror says | Means |
| --- | --- |
| **Sending, but nothing is receiving** | Mirror is ready. Add it in your software. |
| **Sending over NDI** · *1 receiver* | Your software is taking the verses. All is well. |
| **NDI isn't available** | The NDI runtime isn't installed. Install NDI Tools, then press Retry. |
| **NDI output stopped. Retrying…** | Something interrupted NDI. Mirror keeps retrying on its own. |
| **NDI is off** | Someone switched NDI off. Open **Setup** (next to **Look**) and switch **NDI** on. |

## During the service

[Going back to a verse](history.md): recalling a verse from History with
**Alt 1–9**, and how to clear it before a new service.

## Sharp text

Text is sharpest when your software shows Mirror's frames at their real
size. Mirror's **Output size** (under **Setup**) should match your
software's resolution: OBS's canvas, vMix's video format, or ProPresenter's
audience screen. Each guide says where to find it.

## Verses over a camera

Mirror always sends a full picture: the verse on its background. There's no
see-through part, so to lay verses over a camera, set Mirror's background to
**Black** and use your software's luma key, if it has one, which turns
black see-through. The [OBS guide](obs-setup.md) shows how.

## If Mirror isn't in the list

- Check Mirror's strip first (above).
- Both computers must be on the same network. Guest Wi-Fi often hides NDI.
- On Linux, NDI finds sources through Avahi: `systemctl is-active
  avahi-daemon` should say `active`.
- Two copies of Mirror on one network need different names: start the second
  with `--name`, for example `mirror --name "Mirror 2"`.

No NDI software at all? Mirror can also fill a projector or second monitor
by itself: switch on **Display** under **Setup**.
