<h1 align="center">Heavyocity Mosaic - Cinematic Vocal Loop Instrument on Windows 10/11</h1>

<p align="center"><i>Heavyocity Mosaic is a software instrument built around tempo-synced vocal phrases for film, television, and game scoring. Composers and sound designers load it in a DAW to layer, pitch, and reshape recorded vocal loops into cues that lock to the project tempo.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-6f42c1?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Heavyocity Mosaic on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sdkdigital98.github.io/heavyocity-mosaic/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Heavyocity Mosaic

Heavyocity Mosaic is a vocal loop instrument from Heavyocity, a sample library developer known for cinematic scoring tools. Unlike a general-purpose sampler, it ships with a curated set of recorded vocal phrases that are already sliced and mapped to a tempo grid, so the material arrives ready to sequence rather than raw. Each slice can be pitched and filtered independently, and a macro control ties multiple shaping parameters to a single knob for quick adjustment while scoring.

It was built for film, television, and game sessions where a director or producer asks for a vocal texture at a specific tempo and mood. On Windows it runs as a plugin inside a DAW such as Cubase, Reaper, or FL Studio, or in a plugin host, and sits alongside your orchestral and hybrid libraries. Project files, custom phrase edits, and macro assignments save with the DAW session, so the instrument follows the cue rather than living in a separate app.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core 2.5 GHz | Six-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| Host | VST3 or standalone host | VST3 host with 64-bit support |
| Storage | 6 GB free | 12 GB free on an SSD |
| Display | 1280 x 720 | 1920 x 1080 or higher |

## What It Does

* Loads a library of recorded vocal phrases sliced to a tempo grid, so each slice can be triggered in time with the project.
* Sequences slices in a step pattern that follows the host tempo and re-times phrases when the project tempo changes.
* Pitches individual slices up or down by semitone or fine increments without repitching the whole phrase.
* Applies per-slice filter shaping to thin, brighten, or darken individual syllables within a phrase.
* Modulates pitch, filter, and amplitude over time with built-in LFOs and envelopes per slice.
* Maps several shaping parameters to one macro knob, so a single control moves pitch, filter, and modulation together.
* Saves instrument state, macro assignments, and edited patterns inside the DAW project for recall across sessions.

## Why It's Useful

Vocal loops are awkward to use in a score. A recorded phrase is locked to whatever tempo it was sung at, and dropping it into a cue that shifts tempo means it drifts or has to be re-cut by hand. Mosaic slices the phrase on a grid so it can follow the host tempo, which means a cue that speeds up or slows down keeps the vocal in time without manual editing.

Editors often want one syllable brighter or one slice pitched to fit a chord, and doing that in a general sampler is a slow round of mapping and re-mapping. Mosaic exposes pitch and filter per slice on the front panel, so the adjustment happens in seconds while the scene is playing. The macro control matters in a scoring session, where the composer needs to reshape the vocal texture live while a director listens, rather than opening a plugin editor and hunting for parameters.

It also removes the risk of losing work between cues. Because patterns and macro moves save with the DAW project, a revision to one cue does not mean rebuilding the vocal part from scratch. The material stays where the session expects it, alongside the rest of the score.

## Getting Started

1. Run the installer and let it place the VST3 plugin in the default Windows plugin folder.
2. Open your DAW, rescan plugins, and load Heavyocity Mosaic on an instrument track.
3. Set the host tempo to the cue tempo, then load a vocal phrase preset from the browser.
4. Assign the macro knob to the parameters you want to move together, and turn it while the phrase plays to hear the range.
5. Press play with the host transport running and confirm the pattern follows tempo and that the macro changes are audible.

## Common Tasks

**Fit a vocal phrase to a cue tempo.** Load a phrase, set the host tempo, and press play. The slice pattern re-times to the project tempo, so the vocal stays in step as the cue moves.

**Pitch one slice to match a chord.** Select the slice in the step grid, then drag its pitch control to the target interval. The rest of the phrase stays at its original pitch.

**Build a macro for a live pass.** Open the macro assignment view, add pitch, filter, and modulation targets, then set the range for each. Turn the single macro knob during playback to sweep the texture.

**Save a custom pattern into the project.** Edit the step pattern and macro assignments, then save the DAW project. Mosaic recalls the pattern and macro state when the session reopens.

## FAQ

### Does Heavyocity Mosaic run as a standalone app on Windows?

It runs as a VST3 plugin inside a DAW or plugin host. Some hosts offer a standalone wrapper, but the instrument is designed to live inside the session where the cue is being scored.

### Can I change the tempo after building a pattern?

Yes. The slice pattern is tied to the host tempo, so changing the project tempo re-times the phrase. You do not need to rebuild the pattern.

### Does Mosaic let me import my own vocal recordings?

Mosaic is built around its included vocal phrases rather than as a general sample importer. The slicing, pitch, and filter tools are designed for the shipped material.

### Can I use the macro knob for automation in my DAW?

The macro appears as an automatable parameter in most VST3 hosts. You can record macro moves as automation lanes and have them play back with the cue.

## Notes

Heavyocity Mosaic is a product of Heavyocity. Windows, VST3, and DAW names mentioned here are trademarks of their respective owners. Feature availability and host behavior can differ between plugin versions and DAW builds.