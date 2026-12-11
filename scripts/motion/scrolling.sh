# Sourced by scripts/motion-live.sh: the scrolling layout's steps, on workspace 1.

# where TITLE: "x+w" of a window, for the log.
where() { clients | jq -r --arg t "$1" '.[] | select(.title == $t) | "\(.at[0])+\(.size[0]) fs=\(.fullscreen)"'; }
state() { echo "  order: $(col_order); focus $(active)"; for t in "$@"; do echo "  $t $(where "$t")"; done; }
key() { send "mod super down" "sleep 40" "key $1" "sleep 40" "mod super up"; drain; }

settle 2
rec_begin open-lone
open_window r
rec_end 2
state r
[ "$(wwidth r)" -ge 1200 ] || check "a lone window should be Full (r is $(wwidth r) wide)"

rec_begin open-from-full
open_window g
rec_end 2
state r g

# The owner's case: a Full window shown, another window's tab pulled onto the screen's right half.
focus r
state r g
drag_tab g 960 400 tab-onto-full-right
rec_end 2
state r g
on_screen r >/dev/null && on_screen g >/dev/null || check "r and g should share the screen after the drop"
[ "$(wx g)" -gt "$(wx r)" ] || check "g should be on the right of r after the drop"

rec_begin menu-full
width g full
rec_end 2
state r g

rec_begin menu-half
width g half
rec_end 2
state r g

focus g
rec_begin open-from-half
open_window b
rec_end 2
state r g b

# A Full window shown, a tab pulled onto its left half.
open_window y
settle 2
width y full
settle 2
focus y
state r g b y
drag_tab r 300 400 tab-onto-full-left
rec_end 2
state r g b y
[ "$(wx r)" -lt "$(wx y)" ] && on_screen r >/dev/null && on_screen y >/dev/null || check "r should take the left half beside y"

# A Half alone (b, after r left its page? whatever is alone) — make one so: g made Half alone.
focus b
state r g b y
drag_tab g 960 400 tab-onto-half
rec_end 2
state r g b y

# A pair shown, a third tab pulled onto its left side.
drag_tab y 300 400 tab-onto-pair-left
rec_end 2
state r g b y

# Super+drag: the left window of the pair shown onto the right half, then one picked up and put
# back where it was.
left=$(clients | jq -r '[.[] | select(.workspace.id == 1 and .floating == false and .at[0] >= 0 and .at[0] < 640 and .hidden == false)] | sort_by(.at[0]) | .[0].title')
super_drag "$left" 1000 400 super-drag-swap
rec_end 2
state r g b y
super_drag "$left" "$(( $(wx "$left") + $(wwidth "$left") / 2 + 20 ))" 380 super-drag-same
rec_end 2
state r g b y

# A Full window picked up and put back.
width "$left" full
settle 2
super_drag "$left" 700 380 super-drag-full
rec_end 2
state r g b y

# Focus to the next page and back.
rec_begin page-next
key Right
rec_end 2
rec_begin page-prev
key Left
rec_end 2
state r g b y

# A window closed from a pair, and one opened in its place.
focus g
rec_begin close-from-pair
close g
rec_end 2
state r b y
