<h1 align="center">Topaz Video AI 5 - Video Upscaling and Frame Interpolation for Windows 10/11</h1>

<p align="center"><i>Topaz Video AI 5 is a Windows application for upscaling low-resolution footage, denoising, stabilizing, and interpolating frames in a single render pass. This page collects the requirement matrix, model and encoder options, keyboard shortcuts, CLI flags, and fixes that editors and archivists reach for during batch jobs.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-06b6d4?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Topaz Video AI 5 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rituwijaya.github.io/topaz-video-ai-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Topaz Video AI 5 runs on top of a local AI model stack, exposing individual models for upscaling, deinterlacing, noise reduction, stabilization, and frame interpolation. Each job is a chain of these models applied to a source clip and encoded to a chosen output codec.

### What It Does

Reconstructs detail in low-resolution or compressed footage using AI upscaling models, removes temporal and spatial noise, stabilizes handheld footage, and interpolates frames to a higher target frame rate. All operations can be chained in one render so the source is decoded once.

### Who It Is For

Video editors restoring archive material, content creators upscaling SD or 1080p sources to 4K or 8K, sports and gameplay channels needing 60 or 120 fps output, and post houses running unattended batch conversion on GPU workstations.

### What Ships in the Build

The installer delivers the main application, the model manager, the encoder bridge (FFmpeg-based with GPU encoders), and the `tvai` command-line helper for headless and scripted jobs. Models download on demand from Topaz servers on first use.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 22H2 (64-bit) | Windows 11 23H2 or later |
| CPU | 4-core x86-64 with AVX2 | 8-core or higher |
| RAM | 16 GB | 32 GB for 4K sources, 64 GB for 8K |
| GPU or display | NVIDIA GTX 1060 / AMD RX 580, 6 GB VRAM | NVIDIA RTX 4070 or higher, 12 GB or more VRAM |
| Storage | 10 GB free for install, plus model cache | 100 GB or more SSD for source and output |
| Model cache | Roughly 2 to 6 GB per downloaded model set | Dedicated SSD volume, 50 GB or more |

## Key Features

* **AI Upscaling** , renders 480p, 720p, and 1080p sources to 4K or 8K using selectable upscale models.
* **Denoise and Deblock** , removes compression artifacts and sensor noise before or after upscaling in the same chain.
* **Frame Interpolation** , synthesizes intermediate frames to reach 60, 120, or custom frame rates from 24 or 30 fps sources.
* **Stabilization** , computes a motion track and warps the clip to reduce handheld shake without cropping the full frame.
* **Deinterlace and Restore** , converts interlaced SD footage to progressive frames while reconstructing detail.
* **Batch Queue** , stages multiple files with per-file model settings and runs them sequentially or against a target GPU.
* **Hardware Encoders** , exports through NVENC, AMF, QSV, and x264/x265 for bitrate-controlled delivery.
* **Command-Line Helper** , drives the same render chain headless from `tvai` for scheduled or scripted jobs.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Topaz Labs\Topaz Video AI\` | Main application cache, preview frames, and temporary render output |
| `%APPDATA%\Topaz Labs\Topaz Video AI\` | Per-user presets, job history, and UI preferences |
| `%LOCALAPPDATA%\Topaz Labs\Topaz Video AI\models\` | Downloaded AI model weights (upscale, interpolate, stabilize) |
| `%LOCALAPPDATA%\Topaz Labs\Topaz Video AI\logs\` | Application and per-job render logs |
| `%PROGRAMDATA%\Topaz Labs\Topaz Video AI\` | Machine-wide model metadata and encoder bridge binaries |
| `%PROGRAMDATA%\Topaz Labs\Topaz Video AI\license\` | Activation token and license state |

| Setting | Default | Notes |
|---------|---------|-------|
| Default output codec | H.264 (High) | Switch to HEVC, ProRes, or AV1 per preset; ProRes is intermediate-only |
| Preview resolution | Auto (quarter res) | Raising to half or full increases preview render time sharply |
| GPU selection | Auto (fastest) | Pin explicitly when two GPUs are present so queue jobs use the dedicated card |
| Update channel | Stable | Set to Beta to receive new model builds ahead of stable |
| Log verbosity | Info | Set to Debug only when filing a support report; logs grow quickly |
| Telemetry | Enabled | Opt-out is in preferences; does not affect model downloads |
| Auto-launch on render complete | Off | Enables a desktop notification and sound when the queue finishes |

## Mode Comparison

| Mode | Primary model family | Typical use | Relative GPU load | When to pick |
|------|----------------------|-------------|-------------------|--------------|
| Upscale only | Upscale | 720p or 1080p to 4K, clean source | Medium | Source is already sharp but low resolution |
| Denoise plus Upscale | Denoise then Upscale | Compressed web video to 4K | High | Banding and blocking are visible in the source |
| Interpolate only | Frame Interpolation | 24 fps to 60 fps for slow motion | Medium | Motion is the only issue, resolution is fine |
| Stabilize plus Upscale | Stabilization then Upscale | Handheld phone footage to 4K | High | Camera shake is present alongside low resolution |
| Full restore chain | Denoise, Stabilize, Interpolate, Upscale | Archive SD and interlaced film | Very high | Source has multiple defects and a single render is preferred |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Import files | Ctrl + O |
| Add file to queue | Ctrl + Enter |
| Start or pause queue | Space |
| Preview current frame | P |
| Preview short clip | Ctrl + P |
| Toggle side-by-side compare | C |
| Reset current model chain | Ctrl + R |
| Open preferences | Ctrl + , |
| Clear completed jobs | Ctrl + Shift + Delete |
| Toggle fullscreen preview | F11 |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-i` | input path | Source file or folder of sources to process |
| `-o` | output path | Destination file or directory; extension drives the encoder |
| `-m` | model chain | Comma-separated model list, for example `upscale,denoise` |
| `-r` | scale factor | Upscale multiplier such as `2` or `4` |
| `-fps` | integer or `auto` | Target frame rate for interpolation output |
| `-enc` | encoder name | Hardware encoder such as `h264_nvenc`, `hevc_amf`, `x265` |
| `-b` | bitrate string | Target bitrate, for example `20M` or `8000k` |
| `-q` | preset name | Queue preset saved in the application interface |
| `--batch` | none | Process every supported file in the input directory |

```bash
tvai -i "D:\source\ep01.mkv" -o "D:\out\ep01_4k.mp4" -m upscale,denoise -r 4 -fps auto -enc hevc_nvenc -b 25M
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Job completed and output written |
| 1 | Input not found or unsupported container |
| 2 | Model download or license check failed |
| 3 | Encoder initialization failed, check GPU driver |
| 4 | Disk write error or insufficient space for output |

## Troubleshooting

### Model download stalls at "Preparing model"

The first-use model fetch hangs or reports an error after several minutes.

1. Open preferences and confirm the model cache path is writable by the current user.
2. Check that the firewall allows outbound HTTPS to Topaz model delivery endpoints.
3. Clear the partial download under `%LOCALAPPDATA%\Topaz Labs\Topaz Video AI\models\` and retry.
4. Switch the update channel to Stable if you are on Beta, since Beta models can be republished.
5. Retry with the CLI (`tvai -i ...`) to see the raw download error in the console.

### Render queue fails with "encoder initialization failed"

Jobs abort at start with an encoder error even though previews work.

1. Confirm the selected encoder matches the installed GPU driver family (NVENC, AMF, or QSV).
2. Update the GPU driver from the vendor, not Windows Update.
3. Drop the encoder to `x264` or `x265` software to isolate whether hardware is the cause.
4. Reduce VRAM pressure by lowering preview resolution and closing other GPU applications.
5. Reboot and rerun a single short clip before retrying the full queue.

### Preview is slow or the interface becomes unresponsive during a render

Scrubbing previews lags and the UI freezes while a queue is active.

1. Set preview resolution back to quarter and disable live preview during queue runs.
2. Pin the render queue to a single GPU in preferences if two GPUs are present.
3. Close other applications using the GPU, in particular browsers playing video.
4. Check free space on the model cache drive, since low space stalls model paging.
5. Check the per-job log under `%LOCALAPPDATA%\Topaz Labs\Topaz Video AI\logs\` for the slow stage.

### Output has visible banding or lost detail after export

Rendered file looks worse than the preview, with banding in gradients.

1. Confirm the output codec and bitrate in the preset, since low bitrate reintroduces banding.
2. Prefer a 10-bit HEVC or ProRes intermediate for grading and re-encode distribution copies separately.
3. Disable the extra denoise model in the chain if source detail is already acceptable.
4. Export a short test clip at the target bitrate before committing the full queue.

## FAQ

### Can multiple videos be processed in one unattended run?

Yes. Add files to the queue with per-file model chains, then start the queue; it runs sequentially. For scheduled jobs, invoke `tvai` with `--batch` from Task Scheduler and capture the exit code to detect failures.

### How do model updates affect an in-progress batch?

Models are versioned locally in the cache. When an update lands, restart the application so the new weights are loaded; the queue resumes with the current model set. Pinning the update channel to Beta is the only way to receive unreleased models early.

### What output formats are supported for delivery?

Hardware and software encoders cover H.264, HEVC, and AV1 in MP4 or MKV containers, plus ProRes for intermediates. ProRes should stay as an intermediate and be transcoded to H.264 or HEVC for distribution, since player support is limited.

## Notes

Topaz Video AI is a product of Topaz Labs. Windows, NVENC, AMF, and QSV are trademarks of their respective owners. Model availability, encoder behavior, and system requirements vary by release; check the application's release notes for the build you are running.