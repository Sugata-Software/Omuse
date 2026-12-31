# Studio tools and local AI in Omuse 0.14

[User manual](README.md) · [Photo editing](photo-editing.md)

Keep a copy of your original project when upgrading from an older version.

## Compare and reuse looks

Open a photo, select its pixel layer and choose **Develop → Browse colour looks**.
The gallery shows Cinema, Portrait, Landscape, Amber, Silver and Faded on a
small sample of the layer at 100% strength. Select a tile, adjust **Amount** and
add the effect to the editable filter stack. Check the full preview before
applying. A tile samples the current layer, so pending stack changes, masks
and opacity may affect the final appearance.

**Export look + amount as .cube** saves the selected colour transform, including
an imported look if one is selected. Pick a new filename. The export samples a
33 × 33 × 33 grid in encoded sRGB and bakes in Amount. Complex curves, narrow
transitions and clipping can differ slightly on reimport. Other nodes, opacity,
masks, noise and spatial changes are outside this export. Use **Import .cube
look** in another project to reuse it.

## Fit a JPEG to a limit

Choose a JPEG destination in Export. Enter a quality from 1 to 100 or type
`250k` for a 250 KiB limit (256,000 bytes). **Preview** reports the chosen
quality and actual byte count. Omuse tries qualities from 100 down and stops
at the first fit, including the profile and resolution metadata. Tight
targets can take up to 100 encodes. The dimensions stay fixed. If no quality
fits, increase the limit or resize. Target mode accepts up to 16 MP.
Ordinary quality-based file export retains the existing document limit.

## Clean up an edge

In **Guided Mask**, click or box the subject and update the prediction.
Choose an alternative, then try **Fine hair** or **Clothing**. The two passes
use the source picture as a guide, with softer contrast for hair. The edge
width scales down for small photos. If the mask selects clothing alone or
includes the background, try a tighter box before refining. Paint coverage
in or out afterwards. Reset restores the prediction and clears
manual corrections. Keep the result as a layer mask or use it as a selection.
The existing Guided Mask model pack is separate from the Studio models below.

After a selected-area AI removal or replacement, compare the original result
and choose **Keep + match colour, light and grain** to adjust it locally.
This estimates colour offsets and grain from the visible perimeter and varies
the correction vertically. The adjustment is applied at Keep. Use Undo to
revert it. Standard Keep is still available. A selection with no usable
surroundings cannot be matched. The original provider request still requires
the appropriate connection and may incur charges. Finishing makes no extra
provider request.

## Keep projects open together

Open the clock icon in the header for **Recent projects**. Choose **Open in
tab** beside a saved project or **+ New tab** for a blank canvas. Use up to
eight tabs, each with its own history, tools and recovery. A dot marks
unsaved changes.

### Close a document or quit Omuse

In 0.17.3, press **Ctrl+W** to close the active document or click
the **×** beside a tab name. Closing the last document returns to Welcome.
Choose **New document**, **Open document** or **Recent projects** to continue.

**Ctrl+Q** or the window close button quits Omuse. For each document with
unsaved changes, choose **Save**, **Discard changes** or **Cancel**.
Cancel stops at that document. Tabs already closed stay closed.

New saves up to 16 MP include a small PNG cover in the project folder.
Collections use the active page. Older files may have no cover until saved
again. Clearing history leaves the projects and their embedded covers intact.

## Restore, enlarge or relight

Under **Develop → Local AI**, choose **Restore** to denoise and reconstruct
luminance detail at the original size, or **Enlarge 2×** to double each
dimension. Both blend predicted detail into the base image to limit noise
and brightness changes. Start with up to 4 MP and 8192 pixels per side. The enlarged
result must also fit Omuse's canvas limits. Check fine patterns, lettering
and faces carefully. Learned detail can be inaccurate.

**Light from left**, **Light from right** and **Depth map** accept up to
16 MP. These use estimated relative depth from one photograph. Inspect
silhouettes, hair, glass and reflections for incorrect depth or halos.

These tools process the visible composite. **Discard** leaves the project
alone. **Add layer** retains the originals underneath an editable raster
result. Enlargement expands the canvas and leaves the source layers at
their original sizes. Use Undo to restore the previous dimensions. The
depth map is a grayscale layer. It does not store metric distance.

## Transcribe speech

In **Create → Motion**, select an audio file or a video clip. Choose
**Transcribe speech** under Subtitles. A separate audio track takes priority
over clip audio. Use a local recording up to 30 minutes long, including any
trimmed sections. The worker detects speech and language, then aligns cues
to the source trim and audio offset. It uses the recording timestamps to
preserve a delayed audio start and gaps in a video. The preview shows a cue
count and sample.
**Replace cues** commits the track to the canvas. Review wording and timings
in the existing cue editor. Match your motion timeline to the captions before
MP4 export. Soft subtitles and burn-in use the same editable cues.

## Stitch a panorama or merge an HDR bracket

Open **Multi-image merge**. Choose a folder of two to 64 equally sized
photographs. Number files in capture order, such as 01, 02 and 03.
Keep unrelated images out of the folder. Common text and XMP sidecars are
ignored. The decoded sources must fit the 256 MiB import budget.

- **Panorama** aligns neighbouring views and feathers overlaps. Set the
  alignment limit high enough for the translation between consecutive
  frames, up to 1024 pixels. The full sweep may exceed this distance.
  Rotation, parallax and lens projection remain limitations.
- **HDR merge** estimates relative exposure from median linear brightness
  with `auto`. A badly clipped or moving scene may need manual stops such
  as `-2,0,2` in filename order. The result is a bounded 16-bit linear
  layer. There is no motion deghosting or persistent 32-bit radiance file.

Each successful merge adds an editable layer in one undo step.

## Optional local models

Install `uv` and `curl`. From a source checkout matching the app version,
run `bash scripts/install-studio-models.sh` in a Linux terminal or Git Bash
on Windows x64. Keep the app and setup under the same user account. It creates a separate Python 3.12 environment and
checks the SHA-256 digest of each downloaded model file. The tested setup
occupies about 640 MiB, excluding shared package caches. The default folder
is `~/.local/share/omuse/studio-models-v1`. Set `OMUSE_STUDIO_MODELS` for
both setup and Omuse to use a different folder.

The optional worker uses ONNX Model Zoo sub-pixel super-resolution,
Depth Anything V2 Small and faster-whisper tiny. Inference runs locally
on CPU. The worker receives a temporary composite or the chosen media path,
and its temporary results are removed after import. Model downloads are
separate from the executable. The installer does not bundle the weights. Windows model support is experimental.
