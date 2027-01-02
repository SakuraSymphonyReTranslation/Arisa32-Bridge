[Bahasa Indonesia](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/blob/v0.1.1/docs/releases/v0.1.1/id.md) | **English**

# Arisa32 Bridge v0.1.1

This update aligns Bridge Remote Play profiles with Arisa32 Android. Game files stay on the PC while your phone runs the game over your home network.

## Download for your computer

Choose one installer for your computer. On Windows x64, choose EXE if you are unsure.

| File | Purpose |
| --- | --- |
| [Windows EXE installer](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge_0.1.1_x64-setup.exe) | Install on Windows x64. |
| [Windows MSI installer](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge_0.1.1_x64_en-US.msi) | Another installer for Windows x64. You only need one. |
| [Mac Apple Silicon DMG](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge_0.1.1_aarch64.dmg) | Macs with an Apple M1 or newer chip. |
| [Mac Intel DMG](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge_0.1.1_x64.dmg) | Macs with an Intel processor. |
| [Linux DEB](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge_0.1.1_amd64.deb) | Debian or Ubuntu x64. |
| [Linux RPM](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge-0.1.1-1.x86_64.rpm) | Fedora and other RPM-based x64 distributions. |
| [Linux AppImage](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/Arisa32-Bridge_0.1.1_amd64.AppImage) | Linux x64 distributions with compatible libraries and AppImage support. |
| [SHA256SUMS.txt](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.1/SHA256SUMS.txt) | Checksums for all assets, including updater packages and signatures. |

Windows and macOS may show warnings because the packages lack Authenticode or Apple notarization. Updater packages carry a separate signature that Bridge checks before installation.

## Changes and fixes

- D.C. After Seasons is available as a Remote Play profile.
- The catalog now follows the shared Android contract, which records 29 profiles and allows 18 for Remote Play. Automated checks compare metadata and generators across both repositories.
- Onsen Hen, Featuring Yun2!, C.D. Christmas Days, Circus Disk Christmas Days 2 and T.P. Sakura are not yet allowed for Remote Play. Their native save formats and Android profiles still need verification. The README support list now reflects this policy.
- Existing entries for profiles that are not yet allowed keep their ID and custom name. The interface explains the restriction, and users can remove those entries from the shared list. There is no automatic configuration migration or deletion.
- Save formats, the network protocol and Arisa32 v0.9.0 save compatibility remain unchanged. This release does not change the Android APK or user saves.

## Updating from v0.1.0

If your Bridge build already has the App updates menu, select Check now and approve the download and installation. Save your game and stop the Bridge connection first. For older builds without an updater, close Bridge and install to the same location without deleting your settings.

Version v0.1.1 uses a higher version number so the updater can offer this update. Configuration, accounts and user data retain their existing locations.

[Illustrated guide](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/blob/v0.1.1/docs/guide.en.md) · [Remote Play profiles](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/blob/v0.1.1/README.en.md#supported-games)

## Testing and limitations

CI covers Rust core tests, desktop integration, the interface, profile parity and builds for Windows x64, Linux x64, macOS Intel and macOS Apple Silicon. Packages are checked alongside checksums and all seven updater signatures.

The Apple Silicon build is cross-compiled on an Intel runner and has not been run on Apple Silicon hardware. Updater installation and individual Linux distributions have not been tested directly for this release. Available profiles still require testing with each game edition and its native saves.
