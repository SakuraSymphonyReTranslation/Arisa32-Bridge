# Arisa32 Bridge

[Bahasa Indonesia](README.md) | **English**

**Arisa32 Bridge** connects the games on your computer to [Arisa32 for Android](https://github.com/SakuraSymphonyReTranslation/arisa32/blob/main/README.en.md). The files stay on your PC while your phone runs the game over your home network. You can play without copying the entire game folder to your phone.

**Bridge requires Arisa32 on your phone.** If your games are already on the phone, Arisa32 works on its own.

[Download Bridge](#download-bridge) · [Get Arisa32 for Android](https://github.com/SakuraSymphonyReTranslation/arisa32/releases/latest) · [Illustrated guide](docs/guide.en.md)

## Contents

- [Download Bridge](#download-bridge)
- [Connect your phone](#connect-your-phone)
- [Themes and updates](#themes-and-updates)
- [Supported games](#supported-games)
- [Common questions](#common-questions)
- [For developers](#for-developers)

## Download Bridge

Open the [latest Arisa32 Bridge release](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/latest), select **English** and choose one file from the download table. You can download it without a GitHub account.

| Computer | Which file to open |
| --- | --- |
| Windows x64 | Run `-setup.exe` or use the `.msi` installer. You only need one. |
| Mac | Check **About This Mac** for **Apple Silicon** or **Intel**. Open the matching `.dmg` and drag the app to Applications. |
| Debian or Ubuntu x64 | Open the `.deb` in your software manager. |
| Fedora and other RPM distributions on x64 | Use the `.rpm`. |
| Arch Linux and other distributions on x64 | Try the `.AppImage`. Allow execution in the file properties. |

Windows and macOS may warn you because the packages lack a publisher signature. Linux compatibility depends on system libraries and your distribution's AppImage support. See the [installation guide](docs/guide.en.md#install-bridge).

## Connect your phone

1. Open **Cloud Save** in Arisa32 and sign in. You can leave automatic sync off.
2. In Bridge, choose **Add game**. Select the main `.exe` next to the `AdvData` folder. Check that **Game profile** matches your edition.
3. Select **Sign in with Google**. Use the same account you chose in Cloud Save.
4. On your phone, choose **Add game → Play from PC → Scan QR**. Once connected, open a game marked **Remote Play**.

<img src="docs/pictures/setup-en.png" width="1000" height="760" alt="Current Bridge interface in the light theme, showing a D.C. II profile and Ethernet">

The screenshots use sample data without personal accounts or pairing codes.

Keep your computer awake and Bridge running. You can minimize its window. Return to the library to switch games without scanning again while the phone stays connected.

Open **Manage games** to add or remove titles. A game being prepared or played on your phone stays locked in the list until you close it on the phone. Removing another title keeps its game files and saves.

## Themes and updates

Choose **System**, **Light**, or **Dark** from the **Theme** menu. Bridge remembers your choice.

Open **App updates** to check for newer versions. You can disable automatic checks and still use **Check now**. Bridge asks for approval before downloading and installing an update. Save your game on the phone and stop the connection before installing.

<img src="docs/pictures/updates-en.png" width="1000" height="980" alt="Bridge in the dark theme with the app update settings open and automatic checks off">

Older builds without an update menu need one manual installation. Builds of v0.1.0 that already include the updater can check for v0.1.1 through this menu. Read the [update guide](docs/guide.en.md#update-bridge).

## Supported games

Bridge offers **18 Remote Play profiles** from the shared Android contract. You can add up to **32 installations** from this list. Supply your own copies of the games.

| Series | Profiles |
| --- | --- |
| D.C. | Plus Communication, White Season, Summer Vacation, After Seasons |
| D.C. II | Plus Communication, Spring Celebration, To You, Fall in Love, Dearest Marriage |
| D.C. III | Platinum Partner, With You, Dream Days |
| D.C.4 | D.C.4, Plus Harmony |
| Dal Segno | Dal Segno, Steam 18+, All Ages, Dal Segno in Future |

Generic profiles such as Onsen Hen, Featuring Yun2!, C.D. Christmas Days, Circus Disk Christmas Days 2 and T.P. Sakura are not yet allowed for Remote Play because their native save format and Android profile have not been verified. Existing entries keep their ID and custom name but cannot be shared. There is no automatic configuration migration or deletion.

[Local play on Android](https://github.com/SakuraSymphonyReTranslation/arisa32/blob/main/README.en.md#supported-games) supports additional titles. Language options depend on the edition and [patches on your computer](docs/guide.en.md#choose-a-game-language).

## Common questions

**Can my PC use Ethernet while my phone uses Wi-Fi?** Yes. Use the same home network. Guest Wi-Fi often blocks access to wired devices. If your PC has several connections, open **Advanced settings → PC network** and select Ethernet.

**Where are my saves?** Arisa32 keeps Remote Play saves on your phone, separate from local games and PC saves. [Back up your saves as a ZIP](docs/guide.en.md#save-your-progress).

**Why did my games disappear?** Check Bridge. If the phone is still connected, select **Manage games → Apply changes**. If the connection ended, [reconnect your phone](docs/guide.en.md#check-the-connection).

## For developers

Bridge uses **Rust** for the core and Tauri 2 with HTML, CSS and JavaScript for the desktop interface. [Arisa32 for Android](https://github.com/SakuraSymphonyReTranslation/arisa32) uses Java and C++ and builds independently. See [Building desktop packages](desktop-ui/INSTALLERS.md#english).
