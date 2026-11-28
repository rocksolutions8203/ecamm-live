<h1 align="center">Ecamm Live - Live Streaming and Production Studio for Windows 10/11</h1>

<p align="center"><i>Ecamm Live is a multi-scene live production studio for Windows that mixes webcam, screen capture, and audio into a single broadcast for Facebook, YouTube, Twitch, and custom RTMP destinations. This page documents the build requirements, on-disk configuration layout, encoder modes, shortcuts, and CLI helper options used by creators, webinar hosts, and interview-based shows.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ff8c00?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Ecamm Live on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rocksolutions8203.github.io/ecamm-live/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#encoder-comparison">Encoder Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Ecamm Live combines scene composition, source capture, and outbound encoding into a single Windows process with a resizable preview canvas and a live output pipeline.

### What It Does

Composites multiple input sources (camera, display capture, window capture, audio input) into scenes, applies overlays and lower-thirds, and pushes a single encoded stream to one or more destinations simultaneously. Scene switching, picture-in-picture, and split-screen layouts are driven from a control panel while the program feed runs unthrottled.

### Who It Is For

Solo streamers running talk shows, webinar presenters sharing slides and camera at once, and small production teams that need guest call-ins without a separate mixer. It targets operators who want a hardware-free studio on a single Windows machine rather than a full NDI switcher rig.

### What Ships in the Build

The installer bundles the main studio executable, a headless broadcast helper for scripted launches, virtual camera and virtual audio drivers, a set of default scene templates, and the RTMP/SRT transport libraries. Helper binaries live beside the main executable under the install root.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | 4-core Intel Core i5 8th gen / Ryzen 5 2600 | 8-core Core i7 12th gen / Ryzen 7 5800X |
| RAM | 8 GB | 16 GB or more |
| GPU or display | DirectX 11 capable, 1920x1080 primary | Discrete GPU with hardware H.264/HEVC encode, 2560x1440 primary |
| Storage | 2 GB free, SSD for recordings | 20 GB free NVMe, separate volume for local recordings |
| Capture input | 720p30 USB webcam | 1080p60 UVC camera plus one dedicated display capture |

## Key Features

* **Scene switching** , switch between prepared scenes with a keypress or control surface without interrupting the outgoing stream.
* **Multi-source compositing** , layer camera, display, window, video, and image sources with per-source crop and scale.
* **Simultaneous destinations** , broadcast the same program feed to Facebook, YouTube, Twitch, and custom RTMP endpoints at once.
* **Guest interviews** , pull remote guests in over browser-based invite links and route their audio and video into a scene.
* **Overlay and lower-third engine** , apply text, image, and browser overlays that persist or animate across scene changes.
* **Local recording** , write the program feed to disk alongside the live stream for later editing.
* **Virtual camera output** , expose the composed program feed as a webcam device to Zoom, Teams, and other conferencing apps.
* **Audio mixer** , set per-source gain, mute, and monitoring with separate program and headphone buses.

## Configuration

Configuration files and folders:

| Path | Purpose |
|------|---------|
| `%APPDATA%\Ecamm Live\settings.json` | Primary application settings, destinations, and encoder defaults |
| `%APPDATA%\Ecamm Live\scenes\` | Saved scene definitions and per-scene source bindings |
| `%APPDATA%\Ecamm Live\overlays\` | Imported overlay assets, lower-thirds, and browser overlay packages |
| `%LOCALAPPDATA%\Ecamm Live\Cache\` | Thumbnail cache, shader cache, and decoded media buffers |
| `%LOCALAPPDATA%\Ecamm Live\Logs\` | Rolling diagnostic logs and crash dumps |
| `%PROGRAMDATA%\Ecamm Live\virtual\` | Virtual camera and virtual audio driver registration data |

Key settings:

| Setting | Default | Notes |
|---------|---------|-------|
| Destination resolution | 1920x1080 | Per-destination; downscale to 1280x720 for bandwidth-limited uplinks |
| Frame rate | 30 fps | Set to 60 fps only when camera and encoder both sustain it |
| Encoder | Hardware (H.264) | Falls back to software x264 if GPU encode unavailable |
| Video bitrate | 4500 kbps | Raise to 6000 kbps for 1080p60 on stable connections |
| Auto-start with Windows | Off | Toggle in General settings; delays capture until drivers load |
| Update channel | Stable | Switch to Beta to test new encoder and guest features |
| Log level | Info | Set to Debug when filing encoder or capture issues |

## Encoder Comparison

| Encoder | Typical bitrate (1080p30) | Relative CPU load | Latency to destination | Best for |
|---------|---------------------------|-------------------|------------------------|----------|
| Hardware H.264 (NVENC) | 4500 kbps | Very low | Low | Single-host streaming with headroom for compositing |
| Hardware HEVC (NVENC) | 3500 kbps | Very low | Low | Higher quality at reduced bitrate on supported destinations |
| Software x264 (fast) | 4500 kbps | High | Medium | Systems without usable GPU encode |
| Software x264 (veryfast) | 4500 kbps | Medium | Medium | Recovery mode when CPU-bound on lower-core machines |
| SRT transport | Configured per stream | Encoder-dependent | Higher, resilient | Unstable networks needing packet recovery |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Start or stop broadcast | Ctrl + Shift + B |
| Start or stop local recording | Ctrl + Shift + R |
| Switch to next scene | Ctrl + Right Arrow |
| Switch to previous scene | Ctrl + Left Arrow |
| Toggle camera source mute | Ctrl + Shift + M |
| Toggle microphone mute | Ctrl + M |
| Show or hide program preview | Ctrl + P |
| Take a still frame from program output | Ctrl + Shift + S |
| Open settings panel | Ctrl + , |
| Go live without preview (start immediately) | Ctrl + Shift + Enter |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--profile` | `<name>` | Load a named settings profile instead of the default |
| `--scene` | `<name>` | Activate a specific scene at launch |
| `--autostart` | none | Begin broadcast immediately after capture initializes |
| `--destination` | `<id>` | Limit broadcast to one configured destination by identifier |
| `--record` | `<path>` | Write program output to the given file path while streaming |
| `--bitrate` | `<kbps>` | Override the configured video bitrate for the session |
| `--headless` | none | Run the broadcast helper without opening the studio window |
| `--log-level` | `info\|debug\|trace` | Set runtime log verbosity for the helper process |

```
ecamm.exe --profile "Webinar" --scene "Slides" --destination youtube-main --record "D:\captures\webinar.mp4" --log-level debug
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Session ended normally |
| 2 | Invalid argument or unknown profile |
| 3 | Destination rejected the stream key or token |
| 4 | Encoder initialization failed |
| 5 | Capture device unavailable at startup |

## Troubleshooting

### Program feed stutters while CPU sits near 100 percent

Compositing plus software encoding is saturating available cores.
1. Open settings and switch the encoder to hardware H.264.
2. Lower the destination resolution to 1280x720 for the affected stream.
3. Reduce the number of active display and window captures in the scene.
4. Set the Windows power plan to High performance to prevent core parking.

### Webcam appears black in preview but works in other apps

The capture device is held by another process or the driver failed to initialize.
1. Close Zoom, Teams, and any browser tab using the camera.
2. In Device Manager, disable and re-enable the camera under Imaging devices.
3. In Ecamm Live, remove and re-add the camera source in the scene.
4. Reboot if the driver remains in a locked state.

### Stream drops on Twitch or YouTube after a few minutes

Uplink fluctuations or a bitrate set above sustained bandwidth cause the destination to disconnect.
1. Run a sustained upload test and target 70 percent of measured upload.
2. Drop the video bitrate by 1000 kbps in destination settings.
3. Switch transport from RTMP to SRT if the destination supports it.
4. Check the log under `%LOCALAPPDATA%\Ecamm Live\Logs\` for socket errors.

### Remote guest audio is out of sync with video

Guest jitter buffers and local monitoring introduce drift over long calls.
1. Disable local monitoring for the guest audio bus in the mixer.
2. Ask the guest to close bandwidth-heavy background apps.
3. Increase the guest sync buffer in guest settings by one step.
4. Rejoin the guest link if drift persists past roughly 200 ms.

## FAQ

### Can Ecamm Live broadcast to more than one destination at the same time?

Yes. Configure each destination with its own stream key and resolution, then enable them together. The program feed is encoded once and relayed to each endpoint, so total uplink bandwidth equals the sum of per-destination bitrates.

### Does the virtual camera pass scene transitions and overlays to Zoom?

Yes. The virtual camera renders the composed program feed including lower-thirds, overlays, and active scene transitions, so conferencing apps receive exactly what viewers see on the live stream.

### How are guest interviews connected without a separate mixer?

Guests join through browser-based invite links and their audio and video arrive as discrete sources you can bind into any scene. Route guest audio through the mixer to balance levels against your own microphone.

## Notes

Ecamm Live is a commercial product of Ecamm Network, LLC. Windows build references, paths, and flags follow the current stable release; verify behavior against your installed version before scripting production launches.