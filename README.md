# UETweak

UETweak turns off film grain, motion blur, chromatic aberration and other post-processing in Unreal Engine games, and switches on a few stutter and latency settings. It writes them to the game's own `Engine.ini` and takes them out again with one click.

![UETweak main window](docs/screenshot.png)

## Download

Get `UETweak-<version>-win64.zip` from [Releases](https://github.com/misutesu-desu/uetweak/releases), unzip it anywhere and run `UETweak.exe`. There is no installer and nothing keeps running in the background.

The exe is not code-signed, so Windows SmartScreen may show "Windows protected your PC" on first launch. Click More info, then Run anyway. If you would rather not trust a binary, build it from source, see below.

## How it works

- Games are found in your Steam and Epic libraries by their shipping exe, `<Project>\Binaries\Win64\<Project>-Win64-Shipping.exe`, next to a `Content\Paks` folder. For anything else, use Add game folder and pick the install folder.
- The file it edits is the per-user config, usually `%LOCALAPPDATA%\<Project>\Saved\Config\Windows\Engine.ini`. Some games use `WindowsNoEditor`, `WinGDK` or `Documents\My Games` instead, UETweak checks those too.
- That folder only exists after the game has run once. Until then UETweak does not write anything and tells you to start the game first.
- Everything goes into `[SystemSettings]` between `; UETweak begin` and `; UETweak end`. If the section already sets one of the same cvars, that line is commented out and comes back when you revert.
- The first write keeps a copy of the untouched file as `Engine.ini.uetweak-backup`. Revert all removes the block. If UETweak created `Engine.ini` itself, revert deletes it.
- Game files and paks are never touched.

## Tweaks

| Tweak | cvars |
|---|---|
| Remove film grain | `r.FilmGrain=0`, `r.Tonemapper.GrainQuantization=0` |
| Remove chromatic aberration | `r.SceneColorFringeQuality=0` |
| Remove vignette | `r.Tonemapper.Quality=0` |
| Remove motion blur | `r.MotionBlurQuality=0`, `r.MotionBlur.Max=0` |
| Remove depth of field | `r.DepthOfFieldQuality=0` |
| Remove lens flare | `r.LensFlareQuality=0` |
| Remove bloom | `r.BloomQuality=0` |
| Keep compiled shaders on disk | `D3D12.PSO.DiskCache=1`, `D3D12.PSO.DriverOptimizedDiskCache=1` |
| Lower input latency | `r.OneFrameThreadLag=0` |
| Remove engine FPS cap | `t.MaxFPS=0`, `r.VSync=0` |
| Sharpen TAA and TSR output | `r.Tonemapper.Sharpen=0.8` |

## Limits

- A game can force its own value from code or a device profile. Then the tweak does nothing and there is no way to tell from the outside. If you find one, open an issue with the game and the tweak.
- The FPS cap tweak only lifts the engine limit. A frame limit set in the game's own menu still applies.
- Close the game before applying. Some games write their config back on exit.
- Editing `Engine.ini` is a long-standing habit on PC, but some online games forbid changing client config. Check a multiplayer game's rules before using it there.
- Windows only.

## Building

You need Rust and the Visual Studio C++ build tools.

```
cargo build --release
```

The exe ends up in `target\release\uetweak.exe`. `scripts\package.ps1` builds the release zip.

## Support

UETweak is free. If it saved you from film grain, you can support it on [GitHub Sponsors](https://github.com/sponsors/misutesu-desu).

## License

GPL-3.0, see [LICENSE](LICENSE). The bundled fonts, Chakra Petch and IBM Plex, are under the SIL Open Font License 1.1, see `assets/fonts`.
