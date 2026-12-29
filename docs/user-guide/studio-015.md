# Photo, Vector and Create in 0.15.0

These controls are in the development build. Save a copy before trying
[format 21](../project-format.md) features if you still use 0.14.1.

## One document

Choose **Photo** for selections, painting and retouching. **Vector** opens
the selected artwork or starts a new path on the same canvas. The inspector
shows objects and paint controls alongside layers. **Create** brings drawing
tools forward and opens the layout and page controls. Compact headers show
icons with tooltips.

While editing a vector draft, Undo steps through its changes. Enter keeps
the edit as one document step. Escape cancels the current gesture or draft.
Switching out of Vector finishes a valid draft. You can undo a kept vector
edit from the other workspaces.

## Local portrait masks and removal

The optional CPU models are separate downloads. With uv and curl installed,
run the following in the matching checkout using Bash or Git Bash.

```sh
bash scripts/install-studio-models.sh --portrait-tools
```

This installs the [existing Studio runtime](studio-014.md#optional-local-models)
plus about 214 MiB of weights. The installer pins the
[portrait model](https://huggingface.co/senty-au/selfie_multiclass_256x256-ONNX/tree/6db8421a7150ac20558f2c24675078eb3a1a04d0)
and [LaMa](https://huggingface.co/Carve/LaMa-ONNX/tree/c3c0c9e468934d62e79c329e35d82dd09ff8c444).
The worker checks their digests before inference. It uses a temporary 8-bit
copy of the visible canvas, up to 16 megapixels. Processing stays local.

1. Open **Develop → Local AI**. Choose Person, Hair, Face skin or Clothing.
2. Check the cutout. **Use selection** respects the current selection mode.
   Choose Replace for a fresh selection. **Add masked layer** keeps the
   original visible image with an editable grayscale mask. Hide underlying
   layers to see the cutout in isolation. Save the project to reuse it.
3. For removal, select an object and leave some surrounding background.
   Choose **Remove selection · beta** and inspect the preview. **Add layer**
   keeps only the repair. Hide the layer to compare, or undo to remove it.

Portrait recognition uses a 256-pixel model. It groups matching regions
across people. Face skin excludes hair. Fine strands and overlapping
subjects may need hand refinement. Magnetic Lasso uses local image edges,
so it can help with small corrections. LaMa works on a 512-pixel view of
the selected region with context. The context crop is capped at 4096 pixels
per side. Select smaller areas for fine details. Inspect patterns, lettering
and borders carefully because reconstructed content is an estimate.

## Camera Raw

Under Detail, **High ISO** reduces luminance and colour noise while giving
less weight to samples across edges. **Fine edges** sharpens within the local
brightness range. Both turn on Adaptive and replace the current Detail values.
**Reset detail** restores the original defaults. In Curves choose RGB, Red,
Green or Blue, then Contrast, Lift shadows or Linear. The preset replaces
only that channel's points. Drag points to adjust the preview before Apply.

## Vector artwork

Choose **Conic** under Fill paint. Move the centre and angle handle on the
canvas. The colour stops on the axis represent fractions of a clockwise turn.
SVG and PDF embed the painted object as pixels at the artwork resolution.
Save the editable master in Omuse.

In Nodes mode select an anchor. **Alt+Arrow** moves its outgoing handle
by one artwork unit. **Alt+Shift+Arrow** moves its incoming handle. In
Image trace, **Clean scan** removes isolated opaque dust before palette
fitting. Leave it off for intentional single-pixel marks.

## Print and colour

In Export choose **Print & colour** for 16-bit PNG or TIFF. The print size
updates with document density or a 150, 240 or 300 ppi override. Only the
output metadata changes. Pixel dimensions and document resolution stay
unchanged. Use a destination RGB ICC profile or leave the field empty for
sRGB. Display proof settings remain independent. The composite passes through
16-bit sRGB, so out-of-gamut colours can clip. Check the result before print.
CMYK output and hardware printer calibration are outside this workflow.
