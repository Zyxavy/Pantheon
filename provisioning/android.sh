# Sourced by debian.sh after installing OpenJDK.
sdk=${ANDROID_HOME:-$HOME/Android/Sdk}
manager="$sdk/cmdline-tools/latest/bin/sdkmanager"
if [[ ! -x $manager ]]; then
    archive="$temp/android.zip"
    curl -fLsS --retry 3 https://dl.google.com/android/repository/commandlinetools-linux-17093898_latest.zip -o "$archive"
    echo "c71a5ad028f8cd0ed744b0876beb0007f93d082a7ba3e215685bb2b6420da9d3  $archive" | sha256sum -c -
    unzip -q "$archive" -d "$temp/android"
    mkdir -p "$sdk/cmdline-tools"
    mv -Tn "$temp/android/cmdline-tools" "$sdk/cmdline-tools/latest"
fi
"$manager" --sdk_root="$sdk" platform-tools 'platforms;android-36' 'platforms;android-37.0' \
    'build-tools;36.0.0' 'build-tools;37.0.0' 'ndk;27.1.12297006' 'ndk;29.0.14206865'
for part in platform-tools/adb platforms/android-{36,37.0}/android.jar build-tools/{36,37}.0.0/aapt2 ndk/{27.1.12297006,29.0.14206865}/source.properties; do
    [[ -f $sdk/$part ]] || { echo "Missing Android component: $part" >&2; exit 1; }
done
