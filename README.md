<p align="center">
  <img src="assets/icons/rustudio-256.png" width="128" alt="VØID Studio icon">
</p>

<h1 align="center">VØID Studio</h1>

<p align="center">A native editor for Roblox place and model files, built with Rust.</p>

VØID Studio is a community-maintained project for opening, editing and testing
Roblox places and models on desktop and Android. It includes a Luau runtime,
physics, rendering, an Explorer, Properties, script editing, and Play mode.

> This project is independent and is not affiliated with, endorsed by, or
> supported by Roblox Corporation. "Roblox" and "Roblox Studio" are trademarks
> of Roblox Corporation.

## Features

- **Editor:** Explorer, Properties, Output, script tabs, transform tools,
  terrain tools, undo/redo and keyboard shortcuts.
- **Files:** open and save `.rbxl`, `.rbxlx`, `.rbxm` and `.rbxmx` files.
- **Play mode:** Luau execution, physics, characters, sounds, tweens and GUIs.
- **Rendering:** wgpu rendering with lighting, shadows, materials, meshes and terrain.
- **Plugins and Toolbox:** editor plugins and Creator Store browsing.
- **Roblox account:** account sign-in, place access, asset loading and Team Create.
- **AI assistant:** optional Gemini-powered help for script drafting and game planning.
- **MCP server:** tools for AI clients to inspect and work with an open place.

## Source

This repository is the maintained source for VØID Studio:

```sh
git clone https://github.com/anonymoustools-crypto/V-id-studio.git
cd V-id-studio
cargo build --release
```

For Android build requirements and device notes, see
[`docs/ANDROID.md`](docs/ANDROID.md). For development and testing, see
[`docs/DEVELOPING.md`](docs/DEVELOPING.md).

No public release package is advertised here. Build artifacts can be produced
from this source using the repository's GitHub Actions workflows.

## Documentation

- [Android build and device notes](docs/ANDROID.md)
- [Authentication and account handling](docs/AUTH.md)
- [Development guide](docs/DEVELOPING.md)
- [Engine gaps](docs/ENGINE-GAPS.md)
- [Team Create](docs/TEAMCREATE.md)
- [Profiling](docs/PROFILING.md)

## Third-party notices

Third-party components and their required attribution and license information
are documented in [`CREDITS.md`](CREDITS.md). The root source license files
are retained, as are the licenses for vendored dependencies and bundled art.
