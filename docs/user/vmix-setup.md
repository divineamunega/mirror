# Set up vMix with Mirror

Mirror sends verses to vMix as an NDI source. vMix receives NDI on its own,
with no plugin. This takes about five minutes, once per computer. vMix runs
on Windows; Mirror can run on the same PC or another one on the network.

## 1. Install the pieces

| Install | Where | Why |
| --- | --- | --- |
| [Mirror](https://github.com/divineamunega/mirror/releases/latest) | the Mirror computer | draws the verses |
| [NDI Tools](https://ndi.video/tools/) | the Mirror computer | the NDI runtime Mirror sends through |

vMix already includes NDI.

## 2. Start Mirror

Open Mirror. Its strip at the bottom right should say **Sending, but
nothing is receiving**. If it says something else, see
[what Mirror's strip says](README.md#what-mirrors-strip-says).

## 3. Add Mirror as an input

```text
vMix
└─ Add Input  (bottom left)
   └─ More
      └─ NDI / Desktop Capture  (tab)
         └─ CHURCH-PC (Mirror)   ← pick this, then OK
```

1. Press **Add Input** at the bottom left of vMix, then **More**.
2. Open the **NDI / Desktop Capture** tab. vMix lists the NDI sources on the
   network.
3. Pick the one ending in **(Mirror)**, for example `CHURCH-PC (Mirror)`.
   The part before is the name of the computer running Mirror.
4. Press **OK**. Mirror is now an input like a camera: cut or fade to it, or
   put it on an overlay channel.

Mirror's strip should now say **Sending over NDI** with 1 receiver.

## 4. Make the text sharp

1. Right-click the Mirror input and make sure **Low Bandwidth Mode** is
   **off**. Low bandwidth sends a small, blurry stream.
2. Open vMix's **Settings → General** and note the **Video Format**, such as
   1080p.
3. In Mirror, open **Setup** and set **Output size** to the same size (1080p
   is 1920 × 1080). The change is immediate; vMix keeps the input.

## When something's wrong

**Mirror isn't in the NDI list.**
Check Mirror's strip, then the tips in
[if Mirror isn't in the list](README.md#if-mirror-isnt-in-the-list). If
Mirror is on another computer and still doesn't appear, vMix's NDI list can
also add a source by that computer's IP address.

**The input is black or frozen.**
Mirror's strip says whether vMix is receiving. If it is, check the input
isn't muted or behind another layer.

**After a crash or restart.**
Mirror comes back showing what was live, and vMix reconnects to it on its
own.
