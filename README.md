<div align="center">

# Finish Island

**A living island for your Windows desktop.**

Your music, apps, files and alerts in one capsule at the top of your screen.

[**Download for Windows**](https://github.com/ahmedgared/finish-island/releases/latest) · Free and open source (GPL v3)

</div>

## Building it yourself

Everything needed to build, change, release and extend this app - the stack, the folder layout, the
commands, the accounts service, the settings and theme formats, and the traps - is in
[README-DEV.md](README-DEV.md).

## About

Finish Island is a modified build of **Nova Island**, the open source Windows island app by
NOVA-TECH-KIT (<https://github.com/NOVA-TECH-KIT/nova-island>), used and redistributed here under
the GNU General Public License v3.

This repository is an independent project. It is not affiliated with, endorsed by or maintained by
the original authors, and it is not a GitHub fork of their repository: the full source of this build
lives here.

Changes in this build: it presents as Finish Island, the island itself is translated to Arabic
(right-to-left), every part of the island can be re-coloured, re-sized and moved from
Settings › Island, the updater reads this repository's releases, and the layout was redesigned.

The original copyright notices and the GPL v3 licence are kept in this source tree. See
[LICENSE](LICENSE) and the notices in the source files.

## Build

Requires Rust, Node and the WebView2 runtime. The Windows build runs on GitHub Actions:

```
cd nova-next
cargo build --release
```

The installer is built with NSIS (`nova-next/installer/nsis/nova-island.nsi`); the CI workflow in
`.github/workflows` produces the setup `.exe` and the `latest.yml` update manifest.

## Licence

GNU General Public License v3.0. Nova Island and this build are distributed under the same licence;
the source stays published here.
