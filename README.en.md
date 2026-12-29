# Arisa32 Bridge

[Bahasa Indonesia](README.md) | **English**

Short on phone storage? **Arisa32 Bridge** lets [Arisa32 for Android](https://github.com/SakuraSymphonyReTranslation/arisa32/blob/main/README.en.md) read game files from your computer over your home network. Your phone runs the game without copying the entire folder first.

**Bridge requires Arisa32 on your phone.** If your games are already on the phone, Arisa32 works on its own.

[Download Bridge](#download-bridge) · [Get Arisa32 for Android](https://github.com/SakuraSymphonyReTranslation/arisa32/releases/latest) · [Illustrated guide](docs/guide.en.md)

## Contents

- [Download Bridge](#download-bridge)
- [Connect your phone](#connect-your-phone)
- [Supported games](#supported-games)
- [Common questions](#common-questions)
- [For developers](#for-developers)

## Download Bridge

Sign in to GitHub, open [Bridge builds](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/actions/workflows/desktop.yml?query=branch%3Amain+is%3Asuccess) and choose the latest run with a green check. Under **Artifacts**, download the ZIP for your computer and extract it.

| Computer | Which file to open |
| --- | --- |
| Windows x64 | Run `-setup.exe` or use the `.msi` installer. You only need one. |
| Mac | Check **About This Mac** for **Apple Silicon** or **Intel**. Open the matching `.dmg` and drag the app to Applications. |
| Debian or Ubuntu x64 | Open the `.deb` in your software manager. |
| Fedora and other RPM distributions on x64 | Use the `.rpm`. |
| Arch Linux and other distributions on x64 | Try the `.AppImage`. Allow execution in the file properties. |

These are test builds. Windows and macOS may warn you because the packages lack a publisher signature. Linux compatibility depends on system libraries and your distribution's AppImage support. See the [installation guide](docs/guide.en.md#install-bridge).

## Connect your phone

1. Open **Cloud Save** in Arisa32 and sign in. You can leave automatic sync off.
2. In Bridge, choose **Add game**. Select the main `.exe` next to the `AdvData` folder. Check that **Game profile** matches your edition.
3. Select **Sign in with Google**. Use the same account you chose in Cloud Save.
4. On your phone, choose **Add game → Play from PC → Scan QR**. Once connected, open a game marked **Remote Play**.

![Example Bridge setup with D.C. II Plus Communication and Ethernet selected](docs/pictures/setup-en.png)

Keep your computer awake and Bridge running. You can minimize its window. Return to the library to switch games without scanning again while the phone stays connected.

## Supported games

Bridge recognizes **17 profiles**. You can add up to **32 installations** from this list. Supply your own copies of the games.

| Series | Profiles |
| --- | --- |
| D.C. | Plus Communication, White Season, Summer Vacation |
| D.C. II | Plus Communication, Spring Celebration, To You, Fall in Love, Dearest Marriage |
| D.C. III | Platinum Partner, With You, Dream Days |
| D.C.4 | D.C.4, Plus Harmony |
| Dal Segno | Dal Segno, Steam 18+, All Ages, Dal Segno in Future |

[Local play on Android](https://github.com/SakuraSymphonyReTranslation/arisa32/blob/main/README.en.md#supported-games) supports additional titles. Language options depend on the edition and [patches on your computer](docs/guide.en.md#choose-a-game-language).

## Common questions

**Can my PC use Ethernet while my phone uses Wi-Fi?** Yes. Use the same home network. Guest Wi-Fi often blocks access to wired devices. If your PC has several connections, open **Advanced settings → PC network** and select Ethernet.

**Where are my saves?** Arisa32 keeps Remote Play saves on your phone, separate from local games and PC saves. [Back up your saves as a ZIP](docs/guide.en.md#save-your-progress).

**Why did my games disappear?** Check Bridge. If the phone is still connected, select **Manage games → Apply changes**. If the connection ended, [reconnect your phone](docs/guide.en.md#check-the-connection).

## For developers

Bridge uses **Rust** for the core and Tauri 2 with HTML, CSS and JavaScript for the desktop interface. [Arisa32 for Android](https://github.com/SakuraSymphonyReTranslation/arisa32) uses Java and C++ and builds independently. See [Building desktop packages](desktop-ui/INSTALLERS.md#english).
