# Changes

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use Silk Taskbar: what they will notice, in plain words.

## 0.6.4

### New

- Start and other wide panels open above the bar when there is no room for them beside the islands. Before, the islands that
  did not fit went away until the panel was closed.
- The pill can be dragged along the bar like every other island.
- The right end of the bar: choose whether it takes a click or only the pointer, and whether it shows the desktop, goes to the
  previous window, or opens Start or Quick settings. Settings → Bar.
- Click the name of the month in the calendar to choose any month, and jump 5 or 10 years at a time. The wheel turns the pages.
- Type a date where you add to the calendar to go there: `15/3/2027`, `3/2027`, `tháng 3` or `2027`. With something else next to
  it, as in `dentist 15/3 9:00`, it is added on that day.
- The settings can be moved by their top or by the list of pages, and resized by their edges. They come back where you left them.
- Alt+Tab can leave the choice to the keys alone: Settings → Shortcuts → Choose by pointing.
- Right-click a screenshot in the pill to see no more of them there.

### Better

- The island of the apps grows together with the icon under the pointer.

### Fixed

- A click on the cover of what is playing goes to the tab that plays, not only to the browser. It no longer minimises the
  browser when that is already in front.
- Black numbers and symbols of apps in the background can be read on dark glass, and white ones on light glass.
- With screenshots switched off, the message of the Snipping Tool about them stays away too.

## 0.6.3

### New

- Choose which wireless devices are on the bar: the eye in the battery panel hides one, and Settings → Bar has a switch for each.
- Speakers have their own picture. Silk Taskbar knows many by their name; for the others, a click in the battery panel says
  whether it is a speaker or headphones.

### Better

- The calendar opens where the clock is. If you have moved the clock to the right end of the bar, that is where it opens.
- Dragging islands and apps is smoother: they stay where the pointer took them, the others give way sooner, and the glass
  behind the bar keeps still.

- The highlight behind an app icon now grows together with the icon under the pointer, instead of staying small behind it.
  The light of a click does the same.
- The plate of glass behind the bar slides in and out with the bar, and widens the way the islands on it do.
- With the button for the desktop in its corner, the plate ends where the row of islands ends.
- The levels of wireless devices are read less often while the bar is hidden or a game runs, and not at all without the
  battery island. The bar is no longer painted again when no level has changed.

### Fixed

- The weeks of a whole month no longer lie on top of each other on smaller screens. The rest of the panel makes room instead.
- The introduction is shown once. It came back at every start when it had been left by opening something else.
- The glass behind the bar no longer flashes when Start is opened and closed quickly.
- With a bar that hides by itself, the plate could appear without the islands: behind the pill when it had news, or while
  the settings were open. It also came back after it had been switched off.
- The battery island no longer goes empty for a moment, and the time to full no longer starts over, when BatteryHub is just
  writing its file.
- A BatteryHub that ends right after its start is tried again once a minute, not every three seconds.
- Installing over an older version works while BatteryHub is running, and removing Silk Taskbar removes BatteryHub with it.
- Leaving the right end of the bar and coming back at once waits the full moment again before it shows the desktop.

## 0.6.2

### New

- The release now includes a package, `SilkTaskbar-0.6.2-win-x64.zip`. It holds Silk Taskbar together with the portable
  BatteryHub 1.1.5 files (`BatteryHub.exe` and `headsetcontrol.exe`) and BatteryHub's licence. Unzip it into one folder and the
  battery island works without a separate BatteryHub install.
- `--install` copies the bundled BatteryHub files with the program, so the battery island keeps working after install.
- The single `silk-taskbar.exe` is still published for updates and for those who do not need the battery island.

## 0.6.1

### New

- The app is now called Silk Taskbar. It takes its inspiration from Smooth and from Wireless Device Battery Monitor
  (BatteryHub), and is not affiliated with or endorsed by their authors.
- A battery island shows the level of your wireless mouse, keyboard, headset and gamepad. It needs BatteryHub 1.1.5 or newer:
  BatteryHub writes the levels, and Silk Taskbar reads its file. Without BatteryHub the island stays empty and shows no error.
- A continuous plate of glass now lies behind the whole bar, with the islands on top. Turn it off under Settings → Appearance
  or set `plate = false` under `[bar]` in `config.toml`.
- The far right end of the bar works like the Show desktop button of Windows: rest the pointer there for about 0.3 s, or
  click it, to hide or show all windows. Turn it off under Settings → Bar → Islands.
- A new "Apps" theme follows the light or dark mode of Windows programs such as Task Manager, even when the taskbar uses
  the other mode. Choose it under Settings → Appearance → Theme.
- The battery island has two settings under Settings → Bar: Battery file and Battery program, for a different path to the
  BatteryHub file or program. Leave them empty for the defaults.

## 0.6.0

### New

- Silk Taskbar speaks 16 languages: English, Czech, German, Spanish, French, Italian, Hungarian, Polish, Portuguese, Vietnamese, Turkish,
  Russian, Japanese, Korean, and Chinese in both ways of writing. It follows the language of Windows, or the one you choose under
  Settings → General.
- "Dentist tomorrow 3pm" works in all of them, and so does a timer. Silk Taskbar also understands the languages of the keyboards you have
  installed.
- A button in the corner shows the desktop, and a second click brings your windows back. Turn on "Show desktop" under Settings → Bar →
  Islands. It can be dragged along the bar like the others.
- Win and Alt+Tab can open Silk Taskbar in full-screen games too. They follow what you chose under Settings → Shortcuts.
- Win+N opens the notifications, Win+Ctrl+V the volume of each app, and Ctrl+Esc opens Start.
- The clipboard list has a button that clears everything you did not keep, and buttons to copy, keep and delete on the chosen row.
- The limits of Claude can come from the Claude app, without Claude Code. Choose it under Settings → AI limits.
- A click on the cover or the title of a song opens its player.
- Alt+Tab shows a picture of minimized windows.
- Your own events count down in the pill, not only those from calendar links.
- The list of Wi-Fi networks has a button to look again.
- Every download comes with a checksum and a proof that it was built from the public code.

### Better

- The settings stay open next to other windows, so you can look something up while you change them.
- Login codes from notifications are not written to the disk, unless you keep one. Those that older versions kept there are removed.
- Notifications are read only while something shows them, and only when there are new ones.
- The bars of the player follow the music, also when it is quiet or plays on another output.
- Live wallpapers keep moving while a panel is open.
- Panels leave the disks and the power settings alone until something shows them, so they open faster.
- Search finds names with more accents without typing them, and knows more kinds of web addresses.
- Chinese, Japanese and Korean text is drawn inside the field while you compose it.
- Removing Silk Taskbar leaves nothing behind that it added elsewhere.
- The language no longer depends on your region. With Windows in English, Silk Taskbar is in English.

### Fixed

- The Start menu of Windows should no longer open together with ours. That happened with games like Counter-Strike 2, on a busy PC, and
  next to PowerToys. If it still does for you, tell us in which game.
- Start opens only when Win was pressed alone, not after a longer shortcut.
- The taskbar of Windows hides also when Silk Taskbar starts before it. A restart of Explorer is no longer held up, and icons in the background
  come back after it.
- With space reserved for the bar, windows end where it begins again.
- The bar stays while the menu of an icon in the background is open. Their menus open next to them, and a double click reaches them.
- Notifications of Windows make their sound again.
- Silk Taskbar joins WPA3 and older WPA networks, and keeps a saved network when joining fails.
- The brightness of a laptop screen is right on battery, and quick settings notice the charger and waking up.
- Previews of windows come back after the graphics driver was reset.
- A window closed in Alt+Tab no longer leaves a gap, and a last row that is not full stands in the middle.
- "Draw on it" opens the picture in newer versions of the Snipping Tool.
- Space on a button no longer types a space into the search field as well.
- Cleared notifications stay cleared.
- The pill names only programs that really use the microphone.
- The limits of Codex come from the newest session of the account you use.
- Events that repeat once a quarter, every two weeks or on extra dates show on the right days.
- Login codes that look like a year are found, and telephone numbers are not taken for one.
- The calculator reads 5,000 as five thousand, and a price is no longer taken for a time.
- A copy of more than 500 files is kept whole.
- "Run as administrator" keeps what a shortcut hands to its program.
- Steam games are in Start once, not twice.

More than fifty people made this version. For the languages, thank you @AlexBrin, @ltwpzhg3794-cmyk, @NikolaJyun, @giorno3247, @nazunamoe,
@networkchannel, @pavelsiller, @ardakrt, @aquirozdev, @DeadforKen, @miguepaintball, @VitorAf0nso, @luh3o, @recn1, @23xjzjdfqif123175,
@Carpethuret and @Taekominami! For everything else, thank you @4i8, @9050nasser, @AakashMutum, @adityasinha-4real, @akashsaladi,
@benoitzelsmann, @BlackSoul1337, @CJKaufman, @cremedebacuri, @Danielxpj, @daviddimi, @demacrook, @DizaDesire, @dxrk666, @fransobral,
@GOLDSTEALTH, @Hasher95, @Incognito391, @Istiak-ahamed, @lemon079, @lunar-me, @mirpri, @MMETehrani, @Normolo, @p4c1f1cu5, @pyrosensei,
@RevKM, @rudycelekli, @saltlake002, @ssh-gaurav, @uqruu8, @vijaydotin, @vladimirdeynichenko, @VoolFI71, @webtools-dotcom, @X1nDi, @Xiasts,
@yrCodem, @yuvrajsarvaiya505-lgtm, @damian5602, @melkor2193 and @brnmadalena, and everyone who wrote down what went wrong!

## 0.5.0

### New

- Icons of programs in the background can be pinned to the bar. Choose "Pin icons" in quick settings, or go to Settings → Bar → Tray
  icons.
- With a bar on every screen, each can show only the apps that have a window there. It is "Open apps" under Settings → Bar.
- Panels can float beside the bar, so nothing on it moves when they open. Turn on "Floating panels" under Settings → Bar.
- The preview of a player has buttons for previous, pause and next, and they reach that player and no other.
- The volume of each app is one click away: the arrow next to the volume in quick settings.
- The size of the app icons on the bar can be chosen, from 16 to 32 pixels.
- A middle click can close an app instead of opening a new window. There is a switch for it under Settings → Bar.
- The disk island can show how busy the disk is instead of the free space.
- The accent can be the one of Windows. That also follows programs with moving wallpapers when they set it.
- The brightness of a screen that shows HDR can be changed.

### Better

- Search finds files on all disks when Windows is set to index them.
- New programs show up in Start within seconds, and uninstalled ones leave it.
- A click on a notification opens what it is about when the program says where that is.
- The bar steps aside for more games, not only those from Steam.
- Another tab or another page of the settings changes only what is new, and the rest no longer blinks. Changing a colour or a size no
  longer takes you back to the top of the page.
- Icons in the notification area are sharp.
- A picture of the wallpaper stands in for the glass on Windows 10, and the icons there are no longer empty boxes. Silk Taskbar is still made
  for Windows 11.

### Fixed

- SourceTree and other programs that show their progress on the taskbar no longer crash at their start.
- Menus of icons in the background stay open, and the bar no longer covers their last entries.
- Pinned profiles of Chrome and Brave have their own icon, open, and keep their windows to themselves.
- The bar comes back over maximized windows that draw their own title bar.
- Programs that dim the screen or draw on it no longer make the bar go away.
- Alt+Tab goes to the previous window even when the pointer lies over another one.
- Turning off the bar on other screens no longer crashes Silk Taskbar when the settings are open on one of them.
- A laptop beside a bigger screen has its brightness back, and a screen that cannot be dimmed no longer dims another one.
- Events made in other time zones show at the right time. Events on weekdays stay away from the weekend, and those that give their length
  have one.
- "timer 1.5h" runs for an hour and a half, not for fifteen hours.
- A screenshot flies into the pill once, not twice.
- The preview of a colour stays in sight while you pick it.

Most of this was made by people who joined in since the last version. Thank you @yanexx01, @W4L0KI, @marotherwise, @ardakrt, @till-tus,
@AetherLapse, @usopp-sama, @VitorAf0nso, @desmonub, @juminai, @MihCWats, @samu-el, @Kukzze, @yrCodem, @uqruu8, @arex6240,
@Jnyananjan, @dlndaii, @n3vzery, @electr0x0 and everyone who wrote down what went wrong!

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- Silk Taskbar no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings → Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- Silk Taskbar looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.
