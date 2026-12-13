#!/usr/bin/env bash
# 4 Colours sample: Bash
# Comments should be grey.

set -euo pipefail

# Variables and assignments
NAME="world"                 # strings: magenta
COUNT=42                     # numbers: orange
readonly CONFIG_DIR="$HOME/.config/4-colours"
declare -a FRUITS=("apple" "banana" "cherry")
declare -A COLOURS=([red]="#FF203B" [green]="#41ce3c")

# Functions: function names should be bold green.
greet() {
    local who="${1:-$NAME}"  # parameter expansion with a default
    echo "Hello, ${who}!"
    printf 'Tab:\t newline:\n'  # escape characters
}

function count_files {
    local dir="$1"
    find "$dir" -maxdepth 1 -type f | wc -l
}

# Keywords (if / then / for / do / case / while): bold red.
if [[ -d "$CONFIG_DIR" && $COUNT -gt 10 ]]; then
    echo "Config found"
elif [ -f /etc/hosts ]; then
    echo "No config, but hosts exists"
else
    echo "Nothing here" >&2
fi

for fruit in "${FRUITS[@]}"; do
    echo "Fruit: $fruit (${#fruit} letters)"
done

for ((i = 0; i < 3; i++)); do
    echo "Iteration $i"
done

case "$NAME" in
    world | earth) echo "Planet" ;;
    *) echo "Unknown" ;;
esac

i=0
while read -r line; do
    i=$((i + 1))
done < <(printf 'a\nb\n')

# Command substitution, pipes and redirection
TODAY=$(date +%Y-%m-%d)
FILES=$(count_files "." 2>/dev/null || echo 0)
echo "$TODAY: $FILES files, ${COLOURS[red]} is red" | tee /tmp/4-colours.log > /dev/null

# Here-document
cat <<EOF
Name:  $NAME
Count: $COUNT
EOF

greet
greet "4 Colours"
exit 0
