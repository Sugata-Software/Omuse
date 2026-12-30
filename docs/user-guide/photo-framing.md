# Fit a photo to the canvas in Omuse 0.16.0

Press **Ctrl+0** to see the whole page. If part of the photo still disappears
at a page edge, the canvas is cropping it. Press **Ctrl+K**, search for
**Expand canvas to artwork** and press Enter. Omuse grows the page around
the visible layers, including artwork above or to the left of the old page.
Press **Ctrl+Z** to undo the change.

## Start with the right page size

Choose **Open** to start a document at the photo’s own dimensions.
Choose **Add as layer** to place the photo in your current design. For example,
adding a 1280 × 720 photo to a 640 × 480 page gives you three choices.

| Choice | Result |
| --- | --- |
| **Expand canvas** (default) | The page grows to 1280 × 720. The photo stays at full size. Undo removes the layer and restores the previous page in one step. |
| **Fit layer inside** | The page stays 640 × 480. The photo displays at 640 × 360 with 60 pixels of space above and below. Omuse retains the source pixels. Smaller photos stay at their original size. |
| **Keep cropped** | The page stays 640 × 480. You can move the full-size layer to frame a crop, or expand the canvas later. |

To make the page match just one layer, select it, open **Canvas size** and
check the dimensions beside **Canvas to selected layer**. This can shrink
the page and crop other artwork. Use **Expand canvas to artwork** if you
want to keep the rest of the composition in view.

## Before exporting

The image export dialog warns when a visible layer extends beyond the page.
Use **Expand canvas** there to change the actual page, or continue exporting
to keep the crop. A layer’s rectangle can include transparent margins.
Check the result yourself for effects that extend past the layer and for
animated layers that move across the frame.
