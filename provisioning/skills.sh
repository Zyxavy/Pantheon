# Only explicitly selected, public upstream directories. Leave installed skills alone.
revision=6634aff3416b6cd9cc6ac825ab68349096ff35eb
paths=(engineering/codebase-design engineering/domain-modeling productivity/grilling in-progress/software-factory)
for path in "${paths[@]}"; do
    target="$HOME/.agents/skills/${path##*/}"
    if [[ -e $target || -L $target ]]; then
        echo "[keep] ${path##*/}"
    elif $audit; then
        echo "[install skill] ${path##*/}"
    else
        if [[ ! -d $temp/skills ]]; then
            git init -q "$temp/skills"
            git -C "$temp/skills" fetch --depth=1 https://github.com/mattpocock/skills.git "$revision"
            git -C "$temp/skills" checkout -q --detach "$revision"
        fi
        from="$temp/skills/skills/$path"
        [[ -f $from/SKILL.md ]] || exit 1
        mkdir -p "$HOME/.agents/skills"
        cp -RTn "$from" "$target"
    fi
done
