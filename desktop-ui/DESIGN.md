# Arisa32 Bridge appearance

This is a desktop companion for people connecting an Android phone to their own game library. The existing compact setup and connection screens remain in place. The user supplied a D.C. title reference with italic serif lettering, cyan shading, a white outline, and a double underline.

ENERGY 2, RHYTHM 1, MOTION 1. The wordmark carries the identity while the controls stay quiet. Motion is limited to pressed and focus states.

- Keep the connection instructions and game list as the main content because these are the tasks people need to complete.
- Use cyan for the wordmark and a darker related blue for light-theme actions, following the supplied reference.
- Use local italic serif fonts for the wordmark, with Georgia first. The original logo font has not been identified. No font download is needed.
- Use the same small SVG in the app and the login result page so both display the same lettering and colors.
- Keep the warm light background and offer a neutral dark background because the user requested a choice of dark mode.
- Store the theme choice on this computer. Follow the system theme until the user chooses Light or Dark.
- Keep the login result page static and self-contained, including the SVG. Its background follows the browser system preference where supported. Older browsers retain the light background.
- Show an explanation beside an in-use game and disable both its profile and removal controls. The explanation identifies the protected game without relying on color.
- Retain spacing between controls and 44-pixel minimum input heights to support keyboard and pointer use.
- Keep update settings in a separate expandable section below the game controls so maintenance stays accessible without competing with pairing.
- Use a native checkbox for the saved automatic-check preference and a separate manual check button so turning automation off still leaves the user in control.
- Require a confirmation dialog and a stopped connection before downloading an update so installation cannot interrupt a game.
- Show download progress only from the updater byte count. Use an indeterminate bar when the server gives no total size.
