# Play from PC with Arisa32 Bridge

[Bahasa Indonesia](guide.md) | **English** · [Back to the README](../README.en.md)

Install [Arisa32 for Android](https://github.com/SakuraSymphonyReTranslation/arisa32/blob/main/README.en.md) on your phone and Bridge on the computer that holds your games. If the files are already on your phone, follow the [local play instructions](https://github.com/SakuraSymphonyReTranslation/arisa32/blob/main/README.en.md#start-playing).

The screenshots show the current build's interface with sample data. They contain no personal accounts, QR codes or pairing codes.

## Contents

1. [Install Bridge](#install-bridge)
2. [Add a game](#add-a-game)
3. [Connect your phone](#connect-your-phone)
4. [Choose a game language](#choose-a-game-language)
5. [Save your progress](#save-your-progress)
6. [Check the connection](#check-the-connection)
7. [Update Bridge](#update-bridge)

## Install Bridge

Open the [latest release](https://github.com/SakuraSymphonyReTranslation/Arisa32-Bridge/releases/latest), select **English** and download one file for your computer. On Windows x64, run the EXE or MSI. On a Mac, open the DMG and drag Bridge to Applications. Choose **Apple Silicon** for an M1 or newer Apple chip. On Linux, install the DEB or RPM with your software manager.

For an AppImage, open the file properties, allow execution, then double-click the file. If Arch Linux reports a missing `libfuse.so.2`, check for `fuse2`. If your system libraries are incompatible, see [building from source](../desktop-ui/INSTALLERS.md#english). Download packages from this project's own repository.

## Add a game

Use **Theme** at the top of the window to select **Light**, **Dark**, or follow the **System** setting. Your choice is saved on this computer.

Close the game on your computer. Choose **Add game** and select the main executable. In this example, select `DC2PC.exe`. Bridge uses its location to find `AdvData`. Follow the same steps on Linux and macOS. Bridge reads the files without running the EXE.

```text
DC2PC/
├── DC2PC.exe
├── AdvData/
│   ├── MES/
│   └── GRP/
└── id_Data/
    └── MES/
```

<img src="pictures/setup-en.png" width="1000" height="760" alt="Example D.C. II profile and main executable on the computer">

Match **Game profile** to [your edition](../README.en.md#supported-games). If you selected `DST.exe`, check which Steam edition you own. Repeat for other games. The `id_Data` folder is optional and holds an Indonesian patch.

## Connect your phone

1. Use the same home network. Your PC can use Ethernet and your phone can use Wi-Fi. Both devices must be able to reach each other on the same subnet. Google sign-in needs internet access.
2. Sign in to **Cloud Save** in Arisa32. In Bridge, select **Sign in with Google** and choose the same account in your browser. After sign-in, Bridge checks the game list and shows the current title and the number of games checked. Wait for the QR code to appear.
3. On your phone, tap **Add game** or **Select Game Folder** if the library is empty. Choose **Play from PC → Scan QR**. Point the camera at your own computer. If you cannot use the camera, select **Show code** on the computer and **Enter code** on the phone. Enter four digits in each of the four boxes.
4. When Bridge shows **Phone connected**, open **Game Library** on your phone. Choose a **Remote Play** card and wait for the file and folder checks to finish.

<img src="pictures/connected-en.png" width="1000" height="760" alt="Example of a connected phone with Manage games and Disconnect controls">

Keep the QR and digits private. Use **New code** if the timer runs out. Keep the computer awake while you play. Avoid running the same game on the computer or changing its folder. On Linux and macOS, other programs can ignore file locks.

**Want to change the list?** Select **Manage games** in Bridge, add or remove titles, then select **Apply changes**. Allow a few seconds for the phone library to refresh. If you are playing, the changes appear when you return to the library. Removing a title leaves the files on the computer and the saves on the phone.

A game being prepared or played on your phone cannot be removed from the list or assigned a different profile. Close the game on your phone and return to the library to unlock it. You can still manage other games without disconnecting.

<img src="pictures/manage-en.png" width="1000" height="760" alt="Dark theme example with D.C. II in use on the phone, its profile and removal controls locked, and another game still editable">

## Choose a game language

On a Remote Play card, choose **Manage → Game language**. Arisa32 remembers your choice for each game. The base language follows your edition, including official English where available.

To add a translation, exit the game first. On the computer, place a matching patch next to or inside `AdvData`. Use `id_Data/MES` for Indonesian, `eng_data/MES` for English or `jp_Data/MES` for Japanese. Keep the base scripts in `AdvData/MES`. Empty folders and incompatible scripts add no language options.

Choose **Manage games → Apply changes** in Bridge to check again. You can do this without scanning another QR while connected. Importing fonts and language packs from phone storage is available only for local games.

## Save your progress

**Save** and **Quick Save** write to your phone. Remote Play saves are separate from local games and PC saves. Choose **Manage → Remote Play saves → Export ZIP** to back them up. Use **Restore ZIP** to recover a backup.

Save before choosing **Disconnect**. If the connection drops, Remote Play cards disappear temporarily. Reconnect with the same account and game, then load the last completed save. Unsaved progress can be lost.

## Check the connection

| Symptom | What to try |
| --- | --- |
| Google rejects PC sign-in or the sign-in configuration is missing | This happens during Bridge sign-in. Contact the developer with the message shown. Users do not need to create a Google client or share JSON files. Changing the phone IP does not fix the sign-in configuration. |
| Your phone cannot find the PC | Use your main home Wi-Fi. Guest networks can isolate devices. If you have several adapters, select the one connected to your router under **Advanced settings → PC network**. |
| Bridge rejects a code | Check that both devices use the same Google account. Select **New code** and scan again. Keep codes and sign-in files private. |
| Connected but no games appear | Check the profiles and game list in Bridge. Select **Apply changes** and wait in the phone library. |
| Video stutters despite low ping | Ping measures response time. Video also needs a steady flow of data. Try moving closer to the router and pausing large downloads. |

During Remote Play, open the three-dot menu on your phone and select **Show ping**. The Wi-Fi icon in the lower right is green up to 50 ms, orange at 51–150 ms and red above 150 ms. Turn the same option off to hide it.

## Update Bridge

Open **App updates** in the Bridge window. By default, Bridge checks for a newer version about 15 seconds after opening, then every 6 hours. Automatic checks are skipped while a phone connection is active.

- Clear **Check for updates automatically** to turn it off. Your choice is saved on the computer and survives an app restart.
- Use **Check now** for a manual check at any time, including when automatic checks are off.
- When a newer version is available, save your game and return to the phone library. Stop the Bridge connection, choose **Download and install**, then confirm.

<img src="pictures/updates-en.png" width="1000" height="980" alt="App updates in the dark theme, with automatic checks off and Check now still available">

Bridge shows download progress and verifies the package signature before installation. It reopens after installation. Games on the PC and saves on the phone stay in place. An interrupted download or failed verification stops installation. Check again to retry.

Update packages are configured for Windows EXE/MSI installers, Intel/Apple Silicon Mac apps and Linux AppImage/DEB/RPM. Your system may request administrator permission, especially for Linux system packages. Install Bridge through an installer so the system manages its installation location.

Older builds without this menu need one manual installation. Download the current installer, close Bridge and install to the same location without deleting your settings. Builds of v0.1.0 that already include the updater can check for v0.1.1 through this menu. Automatic checks only offer higher versions.
