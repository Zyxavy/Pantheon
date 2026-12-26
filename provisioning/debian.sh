#!/usr/bin/env bash
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
audit=false minimal=false android=false pan=false skills=false
for arg in "$@"; do
    case "$arg" in
        --audit) audit=true ;;
        --minimal) minimal=true ;;
        --android) android=true ;;
        --pan) pan=true ;;
        --skills) skills=true ;;
        *) echo "Unknown option: $arg" >&2; exit 2 ;;
    esac
done
grep -qx 'ID=debian' /etc/os-release || { echo 'Expected Debian.' >&2; exit 1; }
if [[ $EUID == 0 ]]; then
    echo 'Open Debian and configure a regular default user first.' >&2
    exit 1
fi
if ! grep -qi 'WSL2' /proc/sys/kernel/osrelease; then
    echo 'Expected WSL 2. Check the Debian version with wsl --list --verbose.' >&2
    exit 1
fi

dirs=(.local/bin .config/pantheon scratch projects/{personal,work,open-source,experiments,sandbox})
packages=(ca-certificates curl git unzip iproute2 util-linux)
commands=(git curl wslpath powershell.exe)
if ! $minimal; then
    packages+=(build-essential cmake gh libssl-dev pkg-config python3 python3-pip python3-venv ripgrep rsync sqlite3 wget)
    commands+=(gh fnm node npm pnpm uv rustc cargo t3 opencode codex agy)
fi
if $android; then packages+=(openjdk-21-jdk); commands+=(javac sdkmanager adb); fi
if $pan; then commands+=(pan); fi
fragment="$HOME/.config/pantheon/shell.sh"
hook='[ ! -r "$HOME/.config/pantheon/shell.sh" ] || . "$HOME/.config/pantheon/shell.sh"'

if $audit && $skills; then source "$here/skills.sh"; fi
if $audit; then
    # Do not source user profiles or invoke application binaries during inspection.
    echo "[info] PID 1: $(cat /proc/1/comm)"
    if command -v wslinfo >/dev/null; then echo "[info] networking: $(wslinfo --networking-mode)"; fi
    for dir in "${dirs[@]}"; do
        [[ -d $HOME/$dir ]] || echo "[create] ~/$dir"
    done
    for pkg in "${packages[@]}"; do
        [[ $(dpkg-query -W -f='${db:Status-Status}' "$pkg" 2>/dev/null || :) == installed ]] || echo "[apt] $pkg"
    done
    sdk=${ANDROID_HOME:-$HOME/Android/Sdk}
    if [[ -x $HOME/Android/cmdline-tools/latest/bin/sdkmanager ]]; then sdk=$HOME/Android; fi
    export PATH="$HOME/.local/bin:$HOME/.local/share/fnm:$HOME/.local/share/fnm/aliases/default/bin:$HOME/.opencode/bin:$HOME/.cargo/bin:$sdk/platform-tools:$sdk/cmdline-tools/latest/bin:$PATH"
    for cmd in "${commands[@]}"; do
        if command -v "$cmd" >/dev/null; then echo "[ok] $cmd"; else echo "[missing] $cmd"; fi
    done
    if $pan; then
        if [[ -x $HOME/.local/share/pan/bin/pan-search ]]; then echo '[ok] pan-search'
        else echo '[missing] pan-search'; fi
    fi
    if ! $minimal || $skills; then
        pantheon_skill="$HOME/.agents/skills/pantheon/SKILL.md"
        if [[ -f $pantheon_skill ]]; then
            if cmp -s "$here/../skills/pantheon/SKILL.md" "$pantheon_skill"; then echo '[ok] pantheon skill'
            else echo '[keep] pantheon skill differs, review manually'; fi
        else
            echo '[install skill] pantheon'
        fi
    fi
    if [[ ! -e $fragment ]]; then echo '[create] shell defaults'
    elif ! cmp -s "$here/shell.sh" "$fragment"; then echo '[keep] customized shell defaults'; fi
    for rc in .bashrc .profile; do
        grep -Fxq "$hook" "$HOME/$rc" 2>/dev/null || echo "[add hook] $rc"
        if grep -Eq '^[[:space:]]*(export[[:space:]]+)?[A-Za-z0-9_]*(API_KEY|TOKEN|PASSWORD|SECRET)=' "$HOME/$rc" 2>/dev/null; then
            echo "[review] potential credential assignment in $rc"
        fi
    done
    exit 0
fi

temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
cd "$temp"
command -v sudo >/dev/null || { echo 'Debian needs sudo for package installation.' >&2; exit 1; }
sudo apt-get update
sudo apt-get install -y --no-install-recommends "${packages[@]}"
if [[ $(cat /proc/1/comm) != systemd ]]; then
    if [[ ! -e /etc/wsl.conf ]]; then
        printf '[boot]\nsystemd=true\n' | sudo tee /etc/wsl.conf >/dev/null
        echo 'Restart Debian after saving your work to activate systemd.'
    else
        echo '[review] Enable systemd in existing /etc/wsl.conf and restart Debian.'
    fi
fi
for dir in "${dirs[@]}"; do mkdir -p "$HOME/$dir"; done
if [[ ! -e $HOME/shared && ! -L $HOME/shared ]]; then
    winhome=$(powershell.exe -NoProfile -NonInteractive -Command '$HOME' | tr -d '\r')
    if [[ -n $winhome ]]; then
        shared="$(wslpath -u "$winhome")/Shared"
        if [[ -d $shared ]]; then ln -s "$shared" "$HOME/shared"; fi
    fi
fi
if [[ ! -e $fragment && ! -L $fragment ]]; then
    install -m 644 "$here/shell.sh" "$fragment"
elif ! cmp -s "$here/shell.sh" "$fragment"; then
    echo 'Existing shell defaults differ. Review before enabling the hooks.' >&2
    exit 1
fi
for rc in "$HOME/.bashrc" "$HOME/.profile"; do
    if [[ -L $rc ]]; then echo "[keep] linked ${rc##*/}"; continue; fi
    if ! grep -Fxq "$hook" "$rc" 2>/dev/null; then printf '\n%s\n' "$hook" >> "$rc"; fi
done
# Use only the checked-in fragment during setup.
source "$here/shell.sh"
installer() {
    local url=$1
    shift
    curl --proto '=https' -fsSL --retry 3 "$url" -o "$temp/install" || return 1
    bash "$temp/install" "$@"
}
if ! $minimal; then
    if ! command -v fnm >/dev/null; then
        installer https://fnm.vercel.app/install --install-dir "$HOME/.local/share/fnm" --skip-shell
        export PATH="$HOME/.local/share/fnm:$PATH"
    fi
    eval "$(fnm env --shell bash)"
    if ! fnm list | grep -qE "v24[.]"; then fnm install 24; fi
    fnm use 24
    if [[ ! -e $HOME/.local/share/fnm/aliases/default ]]; then fnm default 24; fi
    command -v pnpm >/dev/null || npm install --global pnpm
    command -v uv >/dev/null || UV_NO_MODIFY_PATH=1 installer https://astral.sh/uv/install.sh
    command -v rustc >/dev/null || installer https://sh.rustup.rs -y --no-modify-path --profile minimal
    command -v t3 >/dev/null || installer https://t3.codes/install.sh
    command -v opencode >/dev/null || installer https://opencode.ai/install --no-modify-path
    command -v codex >/dev/null || npm install --global @openai/codex
    command -v agy >/dev/null || installer https://antigravity.google/cli/install.sh
fi
if $skills; then source "$here/skills.sh"; fi
if ! $minimal || $skills; then
    pantheon_src="$here/../skills/pantheon/SKILL.md"
    pantheon_dst="$HOME/.agents/skills/pantheon/SKILL.md"
    if [[ -f $pantheon_src ]]; then
        if [[ -e $pantheon_dst || -L $pantheon_dst ]]; then
            if cmp -s "$pantheon_src" "$pantheon_dst"; then echo '[ok] pantheon skill'
            else echo '[keep] pantheon skill differs, review manually'; fi
        else
            install -Dm644 "$pantheon_src" "$pantheon_dst"
            echo '[installed skill] pantheon'
        fi
    fi
fi
if $android; then source "$here/android.sh"; fi
if $pan; then
    dest="$HOME/.local/share/pantheon/pan"
    for file in bin/pan windows/pan.ps1; do
        mkdir -p "$dest/${file%/*}"
        cp -n "$here/../projects/pan/$file" "$dest/$file"
        cmp -s "$here/../projects/pan/$file" "$dest/$file" || { echo "Review existing Pan $file"; exit 1; }
    done
    chmod +x "$dest/bin/pan"
    if [[ ! -e $HOME/.local/bin/pan && ! -L $HOME/.local/bin/pan ]]; then
        ln -s "$dest/bin/pan" "$HOME/.local/bin/pan"
    fi
    localdata=$(powershell.exe -NoProfile -NonInteractive -Command '$env:LOCALAPPDATA' | tr -d '\r')
    pan_win="$(wslpath -u "$localdata")/Pan"
    key="$pan_win/private/api.key"
    [[ -s $key ]] || { echo 'Run the Windows Pan installation first.' >&2; exit 1; }
    mkdir -p -m 700 "$HOME/.config/pan"
    link="$HOME/.config/pan/api.key"
    if [[ ! -e $link && ! -L $link ]]; then ln -s "$key" "$link"; fi
    [[ $link -ef $key ]] || { echo 'Review existing Pan key link.' >&2; exit 1; }
    if [[ ! -x $HOME/.local/share/pan/bin/pan-search ]] && command -v cargo >/dev/null; then
        CARGO_TARGET_DIR="$HOME/.cache/pan/target" cargo build --release --locked --manifest-path "$here/../projects/pan/Cargo.toml"
        install -Dm755 "$HOME/.cache/pan/target/release/pan-search" "$HOME/.local/share/pan/bin/pan-search"
    fi
    if [[ -d $pan_win/Aethalides ]]; then
        cp -n "$here/../projects/pan/aethalides.py" "$pan_win/Aethalides/aethalides.py"
        cmp -s "$here/../projects/pan/aethalides.py" "$pan_win/Aethalides/aethalides.py" || echo '[keep] Aethalides aethalides.py differs, review manually'
    fi
fi
source "$here/shell.sh"
for cmd in "${commands[@]}"; do
    command -v "$cmd" >/dev/null || { echo "Missing after setup: $cmd" >&2; exit 1; }
done
