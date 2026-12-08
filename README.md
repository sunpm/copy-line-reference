# Copy Line Reference

Copy a file path and the selected line numbers from IntelliJ IDEA, WebStorm or OpenIDEA to your clipboard.

| Selection | Example |
| --- | --- |
| One line or just the caret | `/projects/demo/src/main.ts:12` |
| Several lines | `/projects/demo/src/main.ts:12-18` |
| Project-relative format | `src/main.ts:12-18` |
| Claude Code, project-relative | `@src/main.ts#L12-18` |

## Install

### IntelliJ IDEA and WebStorm

In version 2025.1 or later, install **Copy Line Reference** from **Settings → Plugins → Marketplace**. To download approved updates automatically, enable **Update plugins automatically** in **Settings → Appearance & Behavior → System Settings → Updates**. WebStorm applies them on the next restart. [JetBrains Marketplace](https://plugins.jetbrains.com/plugin/36239-copy-line-reference)

For a manual installation, download the ZIP and select **Settings → Plugins → ⚙ → Install Plugin from Disk…**. [GitHub Releases](https://github.com/sunpm/copy-line-reference/releases/latest) · [Changelog](CHANGELOG.md)

### OpenIDEA

In OpenIDEA 0.1.58 (plugin API 1.21), download the `.oiplugin` file from [GitHub Releases](https://github.com/sunpm/copy-line-reference/releases/latest). Choose **Settings → Plugins → Install Plugin from Package File…** and select the download.

## Use

Select code and press **Control + Command + C** on macOS or **Ctrl + Alt + Shift + P** on Windows and Linux. By default this copies a line reference with an absolute path.

In IntelliJ IDEA and WebStorm, enable **Line reference**, **Claude Code**, or both in **Settings → Tools → Copy Line Reference**. In OpenIDEA, search Settings for **Copy Line Reference** and choose **Formats**.

Each enabled format has its own entry in the editor context menu. **Path format** applies to all enabled formats. Choose **Set per format** to select absolute or project-relative paths separately.

The existing shortcut uses the only enabled format, or **Copy Line Reference** when both are enabled. To assign a dedicated Claude Code shortcut, find **Copy for Claude Code** in **Settings → Keymap**.

## Build and release

For IntelliJ IDEA and WebStorm, with JDK 21 installed, run `./gradlew buildPlugin` (on Windows, `gradlew.bat buildPlugin`). The installable ZIP is written to `build/distributions/`.

For OpenIDEA, install the Rust target with `rustup target add wasm32-wasip2`, then run `bash scripts/build-openidea.sh`. The installable `.oiplugin` is written to `build/distributions/`.

GitHub Actions updates the **Unreleased** section of the [changelog](CHANGELOG.md) from commits on `main` since the last stable tag. A standard GitHub merge contributes one entry with the PR title and number. Squashed and direct commits use their commit titles.

When ready, push a new version tag such as `vX.Y.Z`, or publish it from GitHub Releases. Actions attaches both packages to the GitHub Release and embeds the release notes in the JetBrains ZIP. Use a tag such as `vX.Y.Z-rc.1` for a prerelease.

For stable releases, Actions submits the same ZIP to JetBrains Marketplace with the changelog embedded. Prereleases stay on GitHub. Configure the repository Actions secret `JETBRAINS_MARKETPLACE_TOKEN` once with a token from the plugin owner's [Marketplace profile](https://plugins.jetbrains.com/author/me/tokens). If the submission fails, rerun the failed Marketplace job. Updates become available in the IDE after Marketplace approval.

To build both packages without publishing, run **Build and release** from the Actions tab on a branch.
