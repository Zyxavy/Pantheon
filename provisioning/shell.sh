# Sourced by Bash. Never persist a session-specific fnm directory.
pantheon_prepend() {
    [ -d "$1" ] || return 0
    case ":$PATH:" in
        *":$1:"*) ;;
        *) PATH="$1:$PATH" ;;
    esac
}

if [ -x "$HOME/Android/cmdline-tools/latest/bin/sdkmanager" ]; then
    export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android}"
fi
if [ -n "${ANDROID_HOME:-}" ] || [ -d "$HOME/Android/Sdk" ]; then
    export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
    export NDK_HOME="${NDK_HOME:-$ANDROID_HOME/ndk/29.0.14206865}"
    if [ -d /usr/lib/jvm/java-21-openjdk-amd64 ]; then
        export JAVA_HOME="${JAVA_HOME:-/usr/lib/jvm/java-21-openjdk-amd64}"
    fi
    pantheon_prepend "$ANDROID_HOME/platform-tools"
    pantheon_prepend "$ANDROID_HOME/cmdline-tools/latest/bin"
fi
for directory in .opencode/bin .cargo/bin .local/share/fnm .local/bin; do
    pantheon_prepend "$HOME/$directory"
done
unset directory
unset -f pantheon_prepend
export PATH
if [ -n "${BASH_VERSION:-}" ] && command -v fnm >/dev/null && [ -z "${FNM_MULTISHELL_PATH:-}" ]; then
    eval "$(fnm env --use-on-cd --shell bash)"
fi
