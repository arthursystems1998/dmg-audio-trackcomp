<h1 align="center">DMG Audio Trackcomp - Track and Program Dynamics Compressor on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-44cc11?style=flat" alt="Version 2026"></p>

<p align="center"><i>DMG Audio Trackcomp - track compression, program compression, dynamics shaping, VST plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="DMG Audio Trackcomp on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">Download and Install</h2>

<p align="center">
  <a href="https://arthursystems1998.github.io/dmg-audio-trackcomp/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About DMG Audio Trackcomp

DMG Audio Trackcomp is a dynamics processing plugin from DMG Audio that combines track-level and program-level compression in one interface. It runs as a VST plugin inside a Windows digital audio workstation for mixing and mastering work.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | Display supporting 1280x720 | Display supporting 1920x1080 |
| Storage | 200 MB free for plugin files | 500 MB free, SSD |
| Host | VST2 or VST3 compatible DAW | 64-bit DAW with VST3 support |

## Recipes

### Recipe 1: Insert Trackcomp on a vocal track

Place the plugin on a single vocal channel and set a gentle track compression.

1. Open your DAW mixer and click the insert slot on the vocal track.
2. Choose Trackcomp from the VST3 list and confirm the plugin loads.
3. Set the ratio around 2:1 and pull the threshold until gain reduction peaks near 3 dB.
4. Adjust attack to let consonants through and release to match the phrase length.

**Gotcha:** If the whole mix ducks when the vocal sings, check that Trackcomp is not sitting on a bus in addition to the channel.

### Recipe 2: Switch between track and program compression modes

Use the two compression stages for different jobs in the same session.

1. Load Trackcomp on the track and dial in fast, tight control for peaks.
2. Enable the program-level stage and set a slower attack and release.
3. Compare bypass states on each stage to hear what each one contributes.
4. Save the combined setting as a preset for reuse.

**Gotcha:** Stacking heavy track compression into heavy program compression can flatten transients, so back off the track stage first.
​
### Recipe 3: Tame a dynamic bassline

Even out note-to-note level swings on a bass track.

1. Insert Trackcomp on the bass channel and solo the track.
2. Set a medium attack so the note attack survives and release around 100 to 200 ms.
3. Lower the threshold until the loudest notes pull down 4 to 6 dB.
4. Use the makeup gain control to restore the output level.

**Gotcha:** Too fast a release on bass causes pumping that follows the note rhythm, so lengthen release until it stops.

### Recipe 4: Glue a drum bus

Apply program-level compression across a drum submix.

1. Route all drum channels to a bus and insert Trackcomp on that bus.
2. Enable program compression and set attack slow enough to pass kick transients.
3. Set ratio near 2:1 and lower threshold until gain reduction reads about 2 to 3 dB.
4. Blend the bus back with the dry drums to taste.

**Gotcha:** If the kick loses punch, the attack is too fast for the bus, so increase attack time before touching threshold.

### Recipe 5: Save and recall a preset

Store your compression settings for other projects.

1. Dial in the settings you want to keep on the Trackcomp interface.
2. Open the preset menu and choose the save option.
3. Name the preset and confirm the storage location.
4. Load the preset from the same menu in a new session to verify it recalls.
​
**Gotcha:** Presets saved to a user folder are not copied with a project, so export them separately when moving to another machine.

### Recipe 6: Bypass and A/B the compressor

Compare compressed and uncompressed levels fairly.

1. Use the plugin bypass control on the Trackcomp interface.
2. Match output loudness between bypassed and active states with makeup gain.
3. Toggle bypass repeatedly while the track plays to compare.
4. Note gain reduction meter behavior in both states before deciding.

**Gotcha:** Unmatched makeup gain makes the active state sound better only because it is louder, so level-match before judging.

## FAQ

### Does Trackcomp run as VST2 and VST3 on Windows?

Yes, it installs in both formats, and the correct version depends on what your DAW scans.

### Why does my DAW not list Trackcomp after installation?

The plugin folder may not be in the DAW scan path, so check the VST directory settings and rescan.

### Can I use separate track and program compression settings at once?

Yes, both stages run together on the same instance, and each has its own controls.

### What happens if I open a project without the plugin installed?

The insert slot shows as missing and passes audio unprocessed until Trackcomp is installed again.

## Notes

DMG Audio Trackcomp is a product of DMG Audio. Windows and VST are referenced for compatibility only. All trademarks belong to their respective owners.

<!-- m:c16fe505e6 -->
