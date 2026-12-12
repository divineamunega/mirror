# Set up ProPresenter with Mirror

Mirror sends verses to ProPresenter 7 as an NDI source, which ProPresenter
takes as a **video input**, like a camera. This takes about five minutes,
once per computer. Mirror can run on the ProPresenter computer or another one
on the network.

## 1. Install the pieces

| Install | Where | Why |
| --- | --- | --- |
| [Mirror](https://github.com/divineamunega/mirror/releases/latest) | the Mirror computer | draws the verses |
| [NDI Tools](https://ndi.video/tools/) | the Mirror computer | the NDI runtime Mirror sends through |

ProPresenter 7 already includes NDI.

## 2. Start Mirror

Open Mirror. Its strip at the bottom right should say **Sending, but
nothing is receiving**. If it says something else, see
[what Mirror's strip says](README.md#what-mirrors-strip-says).

## 3. Add Mirror as a video input

```text
ProPresenter
└─ Settings
   └─ Inputs
      └─ Video Inputs  (tab)
         └─ +  Add Video Input
            └─ Device: CHURCH-PC (Mirror)   ← pick this
```

1. Open ProPresenter's **Settings** and go to **Inputs**.
2. On the **Video Inputs** tab, press **+** to add a video input.
3. Name it "Mirror", then in **Device** pick the one ending in
   **(Mirror)**, for example `CHURCH-PC (Mirror)`. The part before is the
   name of the computer running Mirror.
4. Close Settings.

## 4. Put it on screen

The input is now in the **Video Input** playlist in the Media Bin.

- **All service long:** click it there to send it to the audience screens.
  Every verse Mirror shows appears on its own.
- **Only on some slides:** add a **Video Input** action to those slides, or a
  Video Input element in the Slide Editor.

Mirror's strip should now say **Sending over NDI** with 1 receiver.

## 5. Make the text sharp

1. In ProPresenter, open **Screens → Configure Screens** and note the
   audience screen's resolution, such as 1920 × 1080.
2. In Mirror, open **Setup** and set **Output size** to the same size. The
   change is immediate; ProPresenter keeps the input.

## When something's wrong

**Mirror isn't in the Device list.**
Check Mirror's strip, then the tips in
[if Mirror isn't in the list](README.md#if-mirror-isnt-in-the-list).
Renewed Vision's
[NDI troubleshooting](https://support.renewedvision.com/hc/en-us/articles/4403014667283-NDI-Troubleshooting)
covers ProPresenter's side.

**The input is black.**
Mirror's strip says whether ProPresenter is receiving. If it is, check the
input is active on the audience screen and not covered by a slide's
background.

**After a crash or restart.**
Mirror comes back showing what was live, and ProPresenter reconnects to it
on its own.
