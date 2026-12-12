# Set up OBS with Mirror

Mirror sends verses to OBS as an NDI source. This takes about five minutes,
once per computer. Using vMix or ProPresenter instead? See
[the other guides](README.md).

## 1. Install the pieces

| Install | Why |
| --- | --- |
| [Mirror](https://github.com/divineamunega/mirror/releases/latest) | draws the verses |
| [NDI Tools](https://ndi.video/tools/) | the NDI runtime Mirror and OBS talk through |
| [DistroAV](https://github.com/DistroAV/DistroAV/releases) | the OBS plugin that receives NDI |

On Linux, DistroAV's packages pull in the NDI runtime, and NDI finds
sources through Avahi: check `systemctl is-active avahi-daemon` says
`active`.

Restart OBS after installing DistroAV.

## 2. Start Mirror

Open Mirror. Its strip at the bottom right should say **Sending, but
nothing is receiving**. If it says something else, see
[what Mirror's strip says](README.md#what-mirrors-strip-says).

## 3. Add Mirror to a scene

1. In OBS, pick (or make) the scene for verses.
2. Under **Sources**, press **+** and choose **NDI Source**. Name it "Mirror".
3. In **Source name**, pick the one ending in **(Mirror)**, for example
   `CHURCH-PC (Mirror)`. The part before is the computer's name.
4. Set **Bandwidth** to **Highest**. Lower settings send a small, blurry
   preview stream.
5. Press OK. Right-click the source → **Transform** → **Fit to screen**.

```text
OBS
└─ Sources
   └─ +  NDI Source
      └─ Source name: CHURCH-PC (Mirror)   ← pick this
         Bandwidth:   Highest
```

Mirror's strip should now say **Sending over NDI** with 1 receiver.

To put verses over a camera instead of full screen, set Mirror's background
to **Black**, then right-click the Mirror source → **Filters** → **+** →
**Luma Key** in OBS.

## 4. Make the text sharp

Text is sharpest when OBS shows Mirror's frames at their real size, with no
scaling.

1. Mirror sends frames the size of your monitor, which is also the size OBS
   gives its canvas unless someone changed it. The **Output size** row under
   **Setup** in Mirror's window shows the size in use and why: "matches your
   monitor" or "set by you".
2. In OBS, open **Settings → Video** and check **Base (Canvas) Resolution**.
   - If it matches Mirror's output size, you're done.
   - If not, click Mirror's **Output size** and pick the canvas size, or
     **Custom…** and type it (Enter to use it; an odd number is rounded down
     to even, as OBS does). The change is immediate: OBS
     keeps the source, and whatever is live stays live. Mirror remembers it.
3. Judge sharpness in a full-size view: right-click the preview →
   **Fullscreen Projector**. The small preview inside OBS is always scaled
   down and looks soft.

## When something's wrong

**Mirror isn't in the Source name list.**
Check Mirror's strip first. If it says NDI is off, switch NDI on under
**Setup**; if it says NDI isn't available, install NDI Tools. Otherwise close and reopen the NDI source's properties, or restart OBS.
On Linux, make sure Avahi is running (step 1). Two copies of Mirror on one
network need different names: start the second with `--name`.

**The verse shows in Mirror but OBS is black or frozen.**
Mirror's strip tells you if OBS is receiving. If it says it is, the source is
probably hidden or below another source in the scene.

**The text is blurry.**
See step 4. Bandwidth must be Highest, and Mirror's output size should match
OBS's canvas.

**After a crash or restart.**
Mirror comes back showing what was live, and OBS reconnects to it on its own.
You don't need to touch OBS.
