# Omuse Studio 0.13.0 · Nature Studies

[Watch the 82-second film](https://raw.githubusercontent.com/Sugata-Software/Omuse/main/docs/media/omuse-0.13.0-studio-film.mp4) · [English captions](omuse-0.13.0-studio-film.vtt) · [Get the 0.13.0 pre-release](https://github.com/Sugata-Software/Omuse/releases/tag/v0.13.0)

![Stillwater and the Aurora illustration beside the Omuse Studio wordmark](omuse-0.13.0-studio-film-poster.jpg)

A lake, a flower and an illustrated sunset become a set of three posters.
In the [Ask Omuse sequence](https://sugata.com.au/assets/omuse-0.13.0-studio-film.mp4#t=40),
a ceramic still life becomes a gallery poster with editable type.
The film has an instrumental soundtrack and no narration.

## Chapters and visual transcript

| Time | On screen |
| --- | --- |
| 00:00 | A striped sun rises behind the mountains in *Aurora*. The Omuse Studio 0.13.0 wordmark appears on cream paper. |
| 00:08 | **Start with light.** A wipe compares a mountain photograph with its colour grade. **Tune the colour.** The editor shows the Develop panel and histogram. |
| 00:16 | **Change the mood.** A gradient map shifts a yellow flower to orange against deep blue. |
| 00:20 | **A palette from your artwork.** The editor samples eight colours from *Aurora*. The swatches fill the screen, each labelled with its hex value. |
| 00:28 | **Choose your canvas.** A new document offers Square, Portrait, Story and Wide presets. |
| 00:32 | **20 editable templates.** The Design gallery cycles through format filters. Editorial Quote opens as a new square page with the text “Words worth keeping”. |
| 00:40 | **Imagine it. Ask Omuse.** The task picker shows Design & layout, Enhance photo, Caption & alt text, Generate image, Replace selection, Remove object, New background and Expand canvas. |
| 00:45 | **Generate an image.** A ceramic vase and an orange sphere sit on a stone plinth. **Remove an object.** A dotted ring marks the sphere. The sphere and its shadow disappear in this 0.11.0 example. |
| 00:52 | **Design a poster.** Back in 0.13.0, a brief asks for the word FORM in ivory, a subtitle and a coral rule. |
| 00:56 | **Review. Then keep.** Omuse compares the original with the proposed design. The Layers panel shows two live text layers and a live shape over the photograph. |
| 01:04 | The *Nature Studies* project switches between *Stillwater*, *In bloom* and *Afterglow*. Each page has its own editable title. |
| 01:10 | **Export the set.** The Create workspace shows the content pack controls. The three finished posters fan out. |
| 01:16.5 | Omuse Studio 0.13.0 · Linux + Windows · sugata.com.au |

Try [editing a photo](../user-guide/photo-editing.md) or [building a collection](../user-guide/create-content.md).
See the [release record](../release-0130-rc2-qualification.md) for platform limitations.

## Inside the AI sequence

The image comparison uses the [saved generation and removal exports from Omuse 0.11.0](../ai-live-0110-qualification.md).
The dotted ring is an editorial highlight. For this film, we opened the cleaned image
in the 0.13.0 Linux build and submitted this brief in **Ask Omuse → Design & layout**
using ChatGPT via Codex on a subscription.

> Poster. Title FORM top left in ivory 154px. Below, Ceramic Studies in 38px and a coral rule.

After comparing the proposal, we chose **Keep result** and opened Layers.
The film condenses the wait and shows the actual result. This demonstration
covers one live layout workflow. The other tasks in the menu depend on the
[connected provider](../ai-provider-routing.md). See [Ask Omuse](../ai-experience.md) for task details.

## Production and credits

The interface comes from Linux captures of the [0.13.0 runtime](https://github.com/Sugata-Software/Omuse/commit/67b40502da6bc222ddd1bd554ba444dd342b3daa).
Omuse rendered both photo edits and the three poster pages. The opening uses
separate layers of the Aurora illustration. The camera moves, typography,
colour wipes and poster animation were created for the film.

- Mountain lake by Willian Justen de Vasconcellos, [Reflection of Mountains on the Lake](https://www.pexels.com/photo/reflection-of-mountains-on-the-lake-23531520/) · [Pexels licence](https://www.pexels.com/license/).
- Flower by engin akyurt, [Yellow flower with black background](https://unsplash.com/photos/yellow-flower-with-black-background-C6dfdchoYbI) · [Unsplash licence](https://unsplash.com/license/).
- Omuse artwork, wordmark and *Nature Studies* designs by Sugata Software. Typography uses Outfit.
- Original instrumental score generated for this film with OpenAI Sound.

The earlier [Sunset Muse credits](omuse-sunset-muse-credits.md) document the retained photo sources.
The [0.7.0 studio film](omuse-0.7.0-studio-film.md) remains available in the archive.
