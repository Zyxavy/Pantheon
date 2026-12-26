#!/usr/bin/env bash
# Run on Debian WSL. Simulate package installation in a disposable home.
set -euo pipefail
cd "$(dirname "$0")/.."
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
export HOME="$temp/home with spaces"
mkdir -p "$HOME" "$temp/bin"
export PATH="$temp/bin:/usr/bin:/bin"
unset ANDROID_HOME NDK_HOME JAVA_HOME FNM_MULTISHELL_PATH
for cmd in sudo powershell.exe; do ln -s /bin/true "$temp/bin/$cmd"; done
printf '%s\n' '# existing' > "$HOME/.bashrc"
bash provisioning/debian.sh --minimal --audit > "$temp/preview"
test ! -e "$HOME/projects"
test ! -e "$HOME/.profile"
bash provisioning/debian.sh --minimal --pan --skills --audit > "$temp/audit-pan"
grep -Fq '[missing] pan-search' "$temp/audit-pan"
grep -Fq '[install skill] pantheon' "$temp/audit-pan"
test ! -e "$HOME/.agents"
for pass in 1 2; do bash provisioning/debian.sh --minimal; done
test -d "$HOME/projects/sandbox"
grep -Fxq '# existing' "$HOME/.bashrc"
for rc in .bashrc .profile; do
    test "$(grep -c 'pantheon/shell.sh' "$HOME/$rc")" = 1
done
mkdir -p "$HOME/Android/cmdline-tools/latest/bin"
touch "$HOME/Android/cmdline-tools/latest/bin/sdkmanager"
chmod +x "$HOME/Android/cmdline-tools/latest/bin/sdkmanager"
source "$HOME/.profile"
original=$PATH
source "$HOME/.bashrc"
test "$original" = "$PATH"
test "$ANDROID_HOME" = "$HOME/Android"
# Exercise development and Android dispatch without networking or invoking an SDK.
for cmd in gh fnm node npm pnpm uv cargo rustc t3 opencode codex agy javac curl; do
    ln -s /bin/true "$temp/bin/$cmd"
done
for file in platform-tools/adb platforms/android-{36,37.0}/android.jar build-tools/{36,37}.0.0/aapt2 ndk/{27.1.12297006,29.0.14206865}/source.properties; do
    mkdir -p "$ANDROID_HOME/${file%/*}"
    touch "$ANDROID_HOME/$file"
done
chmod +x "$ANDROID_HOME/platform-tools/adb"
bash provisioning/debian.sh --android
printf '%s\n' '# customized' >> "$HOME/.config/pantheon/shell.sh"
if bash provisioning/debian.sh --minimal 2>/dev/null; then exit 1; fi
grep -Fxq '# customized' "$HOME/.config/pantheon/shell.sh"
echo 'Hermes shell checks passed'
