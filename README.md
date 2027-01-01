<img src="assets/icon.svg" width="64" height="64" alt="">

# doom-redux

The original Doom, played from its own WAD files, with a new renderer: ray-traced light and shadow,
sculpted 3D models in place of the sprites, rebuilt wall and floor materials, smooth weapon
animation, haze and a new HUD. Speed, monsters and levels are the original's, because the game
underneath still is the original GPL engine.

**[Download for Mac](https://github.com/jvanderberg/doom-redux/releases/latest/download/Doom-Redux.dmg)**
(Apple silicon, notarized, shareware episode included) · [all releases](https://github.com/jvanderberg/doom-redux/releases)

## Before and after

The same spot in the same level, in the original look on the left and the new one on the right. The
light in the new one comes from the lamps, flames, screens and pools themselves.

![A torch lights a room red](docs/torch.jpg)
![Glowing waste lights a canyon](docs/canal.jpg)
![Candles against a metal wall](docs/candle.jpg)
![The blue door, lit only by its own lamps](docs/bluedoor.jpg)
![Barrels under a ceiling of waste](docs/blood.jpg)
![The red keycard in front of the screens](docs/redkey.jpg)

Press `` ` `` while playing to switch between the two.

## Playing

Open the disk image, drag Doom Redux to Applications and start it. It needs a Mac with Apple silicon.

The shareware episode of Doom is included. To play a game you own instead, put its WAD (`doom.wad`,
`doom2.wad`, …) in `~/Library/Application Support/doom-redux`.

The first start builds the materials from your WAD, which takes a few seconds and about 800 MB in
`~/Library/Caches/doom-redux`. The new materials are written for the first episode; surfaces found only
in other episodes or in Doom II keep their original pixels.

**Tour** in the main menu visits 31 places of the first episode without monsters, a new one every
minute. `N` goes to the next, `B` back, and New Game ends it.

| Key | |
| --- | --- |
| `` ` `` | the original look, and back |
| `\` | original textures |
| `]` | original sprites |
| `[` | original status bar |
| Cmd+F | full screen |

## Building

Needs a Mac, the Xcode command line tools and Rust.

```sh
cargo run --release            # --help lists the options
scripts/bundle.sh              # dist/Doom Redux.app
```

`tools/` holds the Python programs that made the models, HUD and faces in `assets/`, and earlier
experiments with textures. Nothing there is needed to build or play.

## Releasing

Set the version in `Cargo.toml`, commit, and push a tag such as `v0.2.0`. The
[release workflow](.github/workflows/release.yml) builds, signs and notarizes the app and publishes the
disk image. It needs these repository secrets:

| Secret | |
| --- | --- |
| `DEVELOPER_ID_P12` | The Developer ID Application certificate and key, exported as .p12 and base64-encoded |
| `DEVELOPER_ID_P12_PASSWORD` | The .p12's password |
| `NOTARY_APPLE_ID` | Apple ID used for notarization |
| `NOTARY_PASSWORD` | An app-specific password for that Apple ID |
| `NOTARY_TEAM_ID` | The Developer Team ID |

`scripts/build-release.sh` does the same locally with a `notarytool` keychain profile
(`NOTARY_PROFILE=name scripts/build-release.sh`).

## Credits and licence

GPL-2.0-or-later, see [LICENSE](LICENSE). The engine in `engine/` comes from id Software's Doom source
release by way of Chocolate Doom and doomgeneric. The lettering uses Aileron, which its author placed in
the public domain.

`wads/doom1.wad` is the unmodified data file of the Doom shareware, version 1.9. It is copyright
id Software, may be passed on freely as shareware, and is not covered by the GPL. Doom is a trademark of
id Software; this project is not connected with or endorsed by its owners.

Created in [T3 Code](https://t3.codes).
