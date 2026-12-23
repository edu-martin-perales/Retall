#!/bin/bash
# Se ejecuta en cada arranque del contenedor (postStartCommand).
set -euo pipefail

# 1. Firewall: solo la API de Anthropic, su autenticación y crates.io.
sudo /usr/local/sbin/retall-firewall.sh

# 2. Identidad de git del agente. --global escribe en el ~/.gitconfig del
#    contenedor, no en el .git/config del repositorio de tu ordenador.
: "${AGENT_ID:=1}"
git config --global user.name "agente-$AGENT_ID"
git config --global user.email "agente-$AGENT_ID@retall.invalid"
git config --global --add safe.directory /workspace

# 3. El toolchain de rust-toolchain.toml tiene que estar ya instalado: con el
#    firewall, rustup no puede descargarlo.
if [ -f /workspace/rust-toolchain.toml ]; then
  canal=$(sed -n 's/^channel *= *"\(.*\)"/\1/p' /workspace/rust-toolchain.toml)
  if ! rustup toolchain list | grep -q "^$canal-"; then
    echo "ERROR: rust-toolchain.toml pide $canal y la imagen no lo tiene; cambia RUST_VERSION en .devcontainer/ y reconstruye" >&2
    exit 1
  fi
fi

# 4. Datos del juez (no están en git): montados en solo lectura.
if [ -z "$(ls -A "${RETALL_CLASS:-/datos/CLASS}" 2>/dev/null)" ]; then
  echo "AVISO: $RETALL_CLASS está vacía; ejecuta judge/datos/descargar-class.sh en tu ordenador" >&2
fi
