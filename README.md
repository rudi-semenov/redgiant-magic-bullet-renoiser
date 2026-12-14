<h1 align="center">Redgiant Magic Bullet Renoiser - Video Noise Reduction Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-dc2626?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Redgiant Magic Bullet Renoiser - temporal denoising, chroma noise cleanup, grain preservation, video plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Redgiant Magic Bullet Renoiser on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://rudi-semenov.github.io/redgiant-magic-bullet-renoiser/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## In 60 seconds

* Redgiant Magic Bullet Renoiser is a noise reduction plugin for video editors that keeps film grain intact.
* On day one you drop it on a noisy clip and tune temporal and chroma denoise sliders.
* After you press Apply, the clip renders with cleaner shadows and preserved grain texture.

## First 3 clicks

1. Open your NLE, select a noisy clip on the timeline, and click Effect > Video Effects > Magic Bullet > Renoiser.
2. In the Renoiser panel, drag the Temporal Denoise slider right until the flicker in shadows settles.
3. Click the Chroma Cleanup tab, raise the Chroma slider, then press Apply to render the clip.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New Renoiser instance on selected clip |
| Ctrl+S | Save current preset |
| Ctrl+O | Open preset file |
| Ctrl+Z | Undo last slider change |
| Ctrl+Shift+Z | Redo last slider change |
| Space | Toggle before/after preview |
| Ctrl+R | Reset all sliders to default |
| Ctrl+D | Duplicate settings to next clip |
| Ctrl+E | Export current frame as reference |
| F5 | Render preview at full resolution |

## Next steps

* **Build a preset library** - Save your go-to denoise settings per camera and reuse them across projects.
* **Tune grain preservation** - Slide the Grain control to match the source texture before final render.
* **Batch noisy footage** - Apply the same Renoiser instance to multiple clips via copy and paste attributes.
​
## FAQ

### Does Renoiser remove grain along with noise?

No. The grain preservation control holds the original texture while temporal and chroma sliders target noise only.

### Can I preview denoising without rendering the whole timeline?

Yes. Press Space to toggle before/after in the preview window, or F5 for a full resolution frame check.

### Does Renoiser work on log and HDR footage?

Yes. Denoise sliders operate on the working color space, so apply it before your LUT or grade for cleaner results.
​
## Notes

Magic Bullet and Renoiser are trademarks of Red Giant, now part of Maxon. This page is an independent quick-start reference and is not affiliated with or endorsed by Maxon.

<!-- m:3aa2f71dda -->

