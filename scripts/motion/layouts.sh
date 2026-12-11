# Sourced by scripts/motion-live.sh: the other layouts, one workspace each (2 to 6), with three
# windows: opening, Super+drag of the first onto the last, maximize and back, one closed.

n=1
for layout in dwindle master monocle lua:grid lua:columns; do
    n=$((n + 1)); tag=${layout#lua:}
    hc eval "hl.workspace_rule({ workspace = \"$n\", layout = \"$layout\" })" >/dev/null 2>&1 \
        || hc keyword "workspace $n, layout:$layout" >/dev/null 2>&1
    hc dispatch "hl.dsp.focus({ workspace = $n })" >/dev/null
    settle 1.5
    for t in r g b; do
        rec_begin "$tag-open-$t"
        open_window "$t$n"
        rec_end 1.8
    done
    echo "  $tag: $(clients | jq -r --argjson w "$n" '[.[] | select(.workspace.id == $w)] | map("\(.title) \(.at|join(","))+\(.size|join("x"))") | join("; ")')"
    if [ "$tag" != monocle ]; then
        read -r lx ly < <(clients | jq -r --arg t "b$n" '.[] | select(.title==$t) | "\((.at[0] + .size[0]/2)|floor) \((.at[1] + .size[1]/2)|floor)"')
        super_drag "r$n" "$lx" "$ly" "$tag-super-drag"
        rec_end 2
    fi
    focus "g$n"
    rec_begin "$tag-maximize"
    send "mod super down" "sleep 40" "key f" "sleep 40" "mod super up"; drain
    rec_end 1.8
    rec_begin "$tag-unmaximize"
    send "mod super down" "sleep 40" "key f" "sleep 40" "mod super up"; drain
    rec_end 1.8
    rec_begin "$tag-close"
    close "g$n"
    rec_end 1.8
done
