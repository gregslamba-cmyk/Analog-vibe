#!/usr/bin/env bash
set -e

# Script di installazione unica per i plugin CLAP.
# Copia ogni .so release in ~/.clap/Analog-vibe/ senza sovrascrivere i plugin non modificati.

PLUGINS=(
    "greg_fet_comp"
    "greg-a2a"
    "greg_vca_bus_comp"
    "greg-73-gain"
    "greg-73-eq"
    "greg-73-comp"
    "greg-73-strip"
    "greg-a2a-engine"
    "greg-a3a-engine"
    "greg-bus-comp-engine"
    "greg-fet-comp-engine"
    "greg-gate-engine"
    "greg-limiter-engine"
    "greg-surgical-eq-engine"
    "greg-nl-ch-engine"
    "greg-plugtec-engine"
    "greg-class-a-preamp-engine"
    "greg-child-engine"
    "greg-tape-engine"
    "greg-limiter"
    "greg-gate"
    "greg-space"
    "greg_nl_ch"
    "greg_nl_mixer"
    "greg_bay"
    "greg_ms-encoder"
    "greg_ms-decoder"
    "greg_73-comp"
    "greg_73-eq"
    "greg_73-gain"
    "greg_76"
    "greg_a2a"
    "greg_a3a"
    "greg_bus_comp"
    "greg_child"
    "greg_limiter"
    "greg_plugtec"
    "greg_pre_610"
    "greg_surgical_eq"
    "greg_tape"
)

DEST_DIR="$HOME/.clap/Analog-vibe"

mkdir -p "$DEST_DIR"

for plugin in "${PLUGINS[@]}"; do
    SO_FILE="target/release/lib${plugin}.so"
    
    if [ -f "$SO_FILE" ]; then
        # Rimuovi la vecchia installazione se esiste
        rm -f "$DEST_DIR/${plugin}.clap"
        
        # Copia il nuovo .so
        cp "$SO_FILE" "$DEST_DIR/${plugin}.clap"
        echo "Installato: ${plugin}.clap"
    else
        echo "WARNING: $SO_FILE not found, skipping"
    fi
done

echo "Installazione completata!"
