[Bahasa Indonesia](id.md) | **English**

# Arisa32 Bridge v0.1.0

Bridge connects the games on your computer to [Arisa32 for Android](https://github.com/SakuraSymphonyReTranslation/arisa32/releases/latest) over your home network. The files stay on the PC while your phone runs the game. Bridge requires Arisa32 on your phone. Arisa32 also works on its own with games stored on the phone.

## Download for your computer

Choose one installer for your computer. On Windows x64, choose **EXE** if you are unsure.

| File | Purpose |
| --- | --- |
| [Windows EXE installer](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge_0.1.0_x64-setup.exe) | Install on Windows x64. |
| [Windows MSI installer](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge_0.1.0_x64_en-US.msi) | Another installer for Windows x64. You only need one. |
| [Mac Apple Silicon DMG](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge_0.1.0_aarch64.dmg) | Macs with an Apple M1 or newer chip. |
| [Mac Intel DMG](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge_0.1.0_x64.dmg) | Macs with an Intel processor. |
| [Linux DEB](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge_0.1.0_amd64.deb) | Debian or Ubuntu x64. |
| [Linux RPM](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge-0.1.0-1.x86_64.rpm) | Fedora and other RPM-based x64 distributions. |
| [Linux AppImage](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/Arisa32-Bridge_0.1.0_amd64.AppImage) | An option for Arch Linux and other x64 distributions with compatible libraries. |
| [SHA256SUMS.txt](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/download/v0.1.0/SHA256SUMS.txt) | SHA-256 checksums for all assets, including updater packages and signatures. |

Windows and macOS may show warnings because the packages lack Authenticode or Apple notarization. Updater packages carry a separate signature that Bridge checks before installation. Linux compatibility depends on your distribution's system libraries and AppImage support.

## What changed

- Official installers include the Google sign-in configuration. Choose the same account you use for Cloud Save on your phone.
- The sign-in browser opens before game checks begin. After sign-in, a progress bar shows the current title and the number of games checked, then Bridge prepares the phone connection.
- A game being prepared or played on your phone cannot be removed from the list or assigned a different profile. Other games can still be managed without closing Bridge.
- **System**, **Light**, and **Dark** theme choices are saved on your computer. The app and sign-in result page share the same wordmark.
- **App updates** can check for new versions automatically. You can turn this off and still use **Check now**. Downloads and installation require your approval and a stopped Bridge connection.
- The Indonesian and English README and guides now show the current interface, including theme settings, active-game protection and updates.

<img src="../../pictures/manage-en.png" width="1000" height="760" alt="Dark theme with D.C. II locked while in use on the phone, and another game still editable">

The screenshot uses sample data without personal accounts or pairing codes.

## Install the replacement build

This release remains **v0.1.0**. If you have an earlier build, download an installer from the table, close Bridge and install to the same location without deleting your settings. The updater only offers higher versions.

To start playing, sign in to **Cloud Save** in Arisa32, add your games to Bridge and sign in with the same Google account. On your phone, select **Add game → Play from PC → Scan QR** or enter the four groups of digits. Your PC can use Ethernet while your phone uses Wi-Fi on the same home network.

[Illustrated guide](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/blob/v0.1.0/docs/guide.en.md) · [Supported games](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/blob/v0.1.0/README.en.md#supported-games)

## Build checks

The CI workflow covers builds and tests for Windows x64, Linux x64, macOS Intel and macOS Apple Silicon, along with checksum checks and verification of all seven updater signatures. The Apple Silicon build is cross-compiled on an Intel runner and has not been run on Apple Silicon hardware. Updater installation and individual Linux distributions have not been tested directly. This Bridge release replacement does not change the Arisa32 APK.
