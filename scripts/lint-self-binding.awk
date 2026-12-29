# Prints file:line:text for every `name: name` written inside a component (Component {},
# delegate: or sourceComponent:) where `name` is an id of the same file and the file lacks
# `pragma ComponentBehavior: Bound`. There QML looks at the new object's own property before the
# outer id, so the property is set to itself and stays undefined, with no warning (the bar's window
# menu lost its island this way). Two passes: awk -f lint-self-binding.awk FILE... FILE...
BEGIN { half = (ARGC - 1) / 2 }
FNR == 1 { nfile++; depth = 0; open = 0 }
{
    line = $0
    gsub(/"([^"\\]|\\.)*"/, "\"\"", line)
    sub(/\/\/.*/, "", line)
}
nfile <= half {
    if ($0 ~ /^pragma ComponentBehavior: Bound/) bound[FILENAME] = 1
    rest = line
    while (match(rest, /(^|[^A-Za-z0-9_.])id:[ \t]*[A-Za-z_][A-Za-z0-9_]*/)) {
        id = substr(rest, RSTART, RLENGTH); sub(/.*:[ \t]*/, "", id)
        ids[FILENAME, id] = 1
        rest = substr(rest, RSTART + RLENGTH)
    }
    next
}
FILENAME in bound { next }
{
    # Where a component starts, remember how deep it is.
    if (line ~ /(^|[^A-Za-z0-9_.])(Component|(delegate|sourceComponent)[ \t]*:[ \t]*[A-Za-z0-9_.]+)[ \t]*\{/)
        at[++open] = depth
    if (open) {
        n = split(line, part, /[;{}]/)
        for (i = 1; i <= n; i++) {
            gsub(/^[ \t]+|[ \t]+$/, "", part[i])
            if (part[i] !~ /^[A-Za-z_][A-Za-z0-9_]*[ \t]*:[ \t]*[A-Za-z_][A-Za-z0-9_]*$/) continue
            split(part[i], kv, /[ \t]*:[ \t]*/)
            if (kv[1] == kv[2] && (FILENAME, kv[1]) in ids) print FILENAME ":" FNR ":" $0
        }
    }
    depth += gsub(/\{/, "{", line) - gsub(/\}/, "}", line)
    while (open && depth <= at[open]) open--
}
