# Native checks

Browser and unit tests cannot prove these. Run them on a real Mac and in a Windows VM, on a downloaded release build, and record the result below.

**If a check fails, label the failure; don't ship it as working.** Say so in the release notes and README. If Make active fails on a platform, turn it off on that platform. When its checks pass on a platform, remove its **Beta** label there (Settings, the confirmation dialog, README).

Use dedicated test accounts for checks 5 to 7, not sign-ins you depend on. Margin can only tell that it sent a notification; only you can see whether it appeared.

## Both platforms

1. **Test notification.** Settings → General → Notifications → Test notification → **Send test**.
   Expected: a notification titled "Margin · Test notification" appears, and the row says "Sent at …". This is the first check to run on each new macOS version, because the notification plugin uses Apple's deprecated `NSUserNotification` API, which reports no errors. If "Sent at …" shows and nothing appears after allowing Margin in the system's settings and turning off Focus or Do not disturb, record a failure: alerts are not reaching you on this OS.
2. **Permission off.** Turn Margin's notifications off in System Settings → Notifications (Windows: Settings → System → Notifications), then send a test.
   Expected: nothing appears. Margin still says "Sent at …", since desktop systems don't report this to it. Turn notifications back on.
3. **Real threshold or run-out alert.** In Settings → General → Notifications, choose a **Notify at** level below the account's remaining percentage. Use the account until it crosses that threshold.
   Expected: one notification such as "Work · Session 19% left" within one refresh, and no second one on later refreshes. For a run-out warning, use an account quickly with **Run-out warnings** on: "Work · Session runs out around 16:30". Also record a fast usage alert if one fires.
4. **Not-updating alert.** Needs a Claude account and a Codex account that both read fine, **Not updating alerts** on, and Margin not sleeping. This blocks Claude Code on the machine during the test.
   - Block on Mac: `printf '0.0.0.0 api.anthropic.com\n:: api.anthropic.com\n' | sudo tee -a /etc/hosts`, then `sudo dscacheutil -flushcache; sudo killall -HUP mDNSResponder`.
   - Block on Windows: open Notepad as administrator, add `0.0.0.0 api.anthropic.com` and `:: api.anthropic.com` to `C:\Windows\System32\drivers\etc\hosts`, then run `ipconfig /flushdns`.
   - Quit and reopen Margin so it drops its open connection. Wait 30 minutes.
   - Expected: one "<account> · Usage not updating" with body "Can't reach the usage server · Last reading …". The Codex account keeps updating. No repeat in the next 30 minutes.
   - On both systems, remove only the two lines you added to the hosts file, then flush as above.
   - Expected after undo: opening the popover updates the card within seconds, with no further alert. Block again for 30 minutes: one new alert.
   - Silent cases. Expected no alert for each: Wi-Fi off for 40 minutes; the machine asleep for 40 minutes; the same block with only Claude accounts in Margin (Margin can't tell that from being offline).

## Make active

5. **Claude switch and Undo.** Two dedicated Claude accounts, one in `~/.claude` and one in `~/.claude-test`. Start the second with `CLAUDE_CONFIG_DIR=~/.claude-test claude` on Mac or `$env:CLAUDE_CONFIG_DIR="$HOME\.claude-test"; claude` in a separate PowerShell window on Windows. Sign in. In Settings → Accounts, choose **Make active** on the second account and confirm.
   Expected: no Keychain prompt on Mac. The toast says it is active and the **Active** tag moves. Press **Undo** before the toast disappears. Both folders should return to their original accounts with no prompt.
   Switch again. Start Claude Code in each folder and run `/status`. The default should show the second account and the test folder should show the first. On Mac, Keychain Access lists `Margin backup` items.
   On Windows, repeat with `claude` closed and with it open.
6. **Still signed in the next day.** After check 5, leave Margin and both CLIs alone overnight, then use `claude` in both folders.
   Expected: both still signed in, with neither account signed out in Margin.
7. **Codex switch.** Two dedicated Codex accounts, the second signed in with `CODEX_HOME=~/.codex-test codex login` on Mac or `$env:CODEX_HOME="$HOME\.codex-test"; codex login` in a separate PowerShell window on Windows. Quit Codex, including the desktop app and its background helper, then **Make active** and confirm.
   Press **Undo** before reopening Codex. Both folders should return to their original accounts. Switch again and reopen Codex. The CLI and desktop app should use the new account. While Codex is running, Make active refuses with a message. Check the next day as in check 6.

## Windows

8. **Install.** Run `Margin_<version>_x64-setup.exe`, past SmartScreen with **More info → Run anyway**.
   Expected: Margin starts in the tray with no console window. Also install the MSI once.
9. **In-app update.** Install the previous release, then Settings → General → Updates → **Check for updates**, then **Install and restart**.
   Expected: Margin restarts on the new version with accounts and settings kept.
10. **Toast.** A test notification on Windows 11, and on Windows 10 if available.
    Expected: the toast names Margin. Clicking it while on screen opens the popover.
11. **Display scaling.** At 125%, 150%, and 200% (Settings → System → Display), open the popover and Settings.
    Expected: sharp text, no clipping, anchored to the tray, also on a secondary monitor if there is one.
12. **Taskbar icon.** At 16px on light and dark taskbars, with the taskbar on two different edges.
    Expected: the number is legible and its meter colour can be read in each. Repeat with Settings → General → Tray → **Tray style** set to Ring.
13. **Command line.** In Command Prompt, run `"%LOCALAPPDATA%\Margin\Margin.exe" --line` (MSI installs use `"%ProgramFiles%\Margin\Margin.exe" --line`). Repeat with `--line --all` and `--json | more`.
    Expected: the same usage as the popover.

## Mac

14. **In-app update, menu bar, and sleep.** Update in the app from the previous release. Check the popover against the icon on a light and a dark menu bar. Sleep and wake.
    Expected: new version with settings kept, popover under the icon, and the tray updated within 10 seconds of waking.
    With two or more accounts: one number per account in Accounts order, each about as tall as the clock's digits and sitting on the same line, sharp on a Retina and a non-Retina display, and the tooltip names each account. Switch **Tray account** to one account, then **Tray style** to Ring: the icon narrows each time and the popover stays under it.
15. **12-hour clock.** Turn on 12-hour time in System Settings → General → Date & Time, then restart Margin.
    Expected: notifications and the popover show times like "4:30 PM".
16. **Claude Code statusline.** Add `margin --line` to Claude Code's statusline as in the README.
    Expected: it matches the popover, and shows the account the terminal uses.

## Both platforms, over time

17. **Autostart after a reboot.** Turn on **Start at login** and reboot.
    Expected: Margin is in the tray after login, once, and refreshes without being opened. Turn it off and reboot: Margin does not start.
    Mac: turn on **Start at login** in a copy opened from the DMG or Downloads, quit, move Margin to Applications, open it from there, and reboot. Windows: turn it on, quit, move `Margin.exe` to another folder, open it there, and reboot.
    Expected: Margin starts once after login, from the new location.
18. **Idle overnight, Claude.** Leave a Claude account unused overnight with Margin running, and don't run `claude`.
    Expected in the morning: the card shows a current reading or "Idle, last read …", not "Signed out", and never a fresh-looking old number. A limit whose reset passed overnight shows "Reset 14:00, not read since" with no percentage. After running `claude`, a reading returns within 60 seconds (Keychain accounts: at their next refresh), with no "Usage not updating" notification for the expired token.
19. **Weekly digest.** Turn on **Weekly digest**.
    Expected: one notification the next Monday at or after 09:00, not two.
20. **Uninstall.** Follow [install.md](install.md).
    Expected: Margin exits cleanly and CLI sign-ins still work.

## First run and reporting

21. **Start at login prompt.** On a fresh install with at least one account and **Start at login** off, open the popover.
    Expected: a "Start at login" prompt with **Not now** and **Turn on**. **Not now** stays dismissed after a restart. **Turn on** turns it on in Settings, and the prompt doesn't come back.
22. **Applications warning (Mac).** Open Margin from the mounted DMG or from Downloads, then from Applications.
    Expected: "Move Margin to Applications so Start at login keeps working." shows outside Applications and not inside it.
23. **Report a problem.** Settings → Support → **Report a problem**, then **Open GitHub issue**. Don't submit it.
    Expected: the preview and the opened page show the version, OS, account counts and error kinds, with no emails, account names, folder paths, or tokens.

## Results

Copy a row for each run. Link an issue for every failure.

| Date | Version | Platform and OS version | Checks | Pass or fail | Notes |
| --- | --- | --- | --- | --- | --- |
|  |  |  |  |  |  |
