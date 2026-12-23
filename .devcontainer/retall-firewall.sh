#!/bin/bash
# Firewall del contenedor (/usr/local/sbin/retall-firewall.sh), a partir de init-firewall.sh del contenedor de
# referencia de anthropics/claude-code (.devcontainer/init-firewall.sh).
#
# Salida permitida, y nada más:
#   - API de Anthropic:        api.anthropic.com
#   - Autenticación:           platform.claude.com, claude.ai
#   - Registro de Rust:        crates.io, index.crates.io, static.crates.io
#   - DNS (para resolver esos nombres) y loopback.
#
# Cambios respecto a la referencia: sin rangos de GitHub, npm, sentry,
# statsig ni VS Code; sin SSH saliente; sin acceso a la red del anfitrión;
# IPv6 cerrado.
#
# Las IP se resuelven al arrancar. Si un CDN las cambia y cargo deja de
# descargar, vuelve a ejecutar: sudo /usr/local/sbin/retall-firewall.sh
set -euo pipefail
IFS=$'\n\t'

DOMINIOS=(
  "api.anthropic.com"
  "platform.claude.com"
  "claude.ai"
  "crates.io"
  "index.crates.io"
  "static.crates.io"
)

# 1. Guarda las reglas del DNS interno de Docker antes de vaciar nada.
DOCKER_DNS_RULES=$(iptables-save -t nat | grep "127\.0\.0\.11" || true)

iptables -P INPUT ACCEPT
iptables -P FORWARD ACCEPT
iptables -P OUTPUT ACCEPT
iptables -F
iptables -X
iptables -t nat -F
iptables -t nat -X
iptables -t mangle -F
iptables -t mangle -X
ipset destroy allowed-domains 2>/dev/null || true

# 2. Restaura solo el DNS interno de Docker.
if [ -n "$DOCKER_DNS_RULES" ]; then
  echo "Restaurando las reglas del DNS de Docker..."
  iptables -t nat -N DOCKER_OUTPUT 2>/dev/null || true
  iptables -t nat -N DOCKER_POSTROUTING 2>/dev/null || true
  echo "$DOCKER_DNS_RULES" | xargs -L 1 iptables -t nat
else
  echo "No hay reglas del DNS de Docker que restaurar"
fi

# 3. DNS y loopback, antes de cualquier restricción.
iptables -A OUTPUT -p udp --dport 53 -j ACCEPT
iptables -A INPUT -p udp --sport 53 -j ACCEPT
iptables -A INPUT -i lo -j ACCEPT
iptables -A OUTPUT -o lo -j ACCEPT

# 4. Conjunto de IP permitidas.
ipset create allowed-domains hash:net
for dominio in "${DOMINIOS[@]}"; do
  echo "Resolviendo $dominio..."
  ips=$(dig +noall +answer A "$dominio" | awk '$4 == "A" {print $5}')
  if [ -z "$ips" ]; then
    echo "ERROR: no se pudo resolver $dominio"
    exit 1
  fi
  while read -r ip; do
    if [[ ! "$ip" =~ ^[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}$ ]]; then
      echo "ERROR: IP no válida de $dominio: $ip"
      exit 1
    fi
    echo "Añadiendo $ip ($dominio)"
    ipset -exist add allowed-domains "$ip"
  done <<< "$ips"
done

# 5. Políticas: todo cerrado salvo lo anterior.
iptables -P INPUT DROP
iptables -P FORWARD DROP
iptables -P OUTPUT DROP
iptables -A INPUT -m state --state ESTABLISHED,RELATED -j ACCEPT
iptables -A OUTPUT -m state --state ESTABLISHED,RELATED -j ACCEPT
iptables -A OUTPUT -p tcp --dport 443 -m set --match-set allowed-domains dst -j ACCEPT
iptables -A OUTPUT -j REJECT --reject-with icmp-admin-prohibited

# 6. IPv6: cerrado salvo loopback. Si ip6tables no funciona, solo se acepta
#    seguir cuando el contenedor no tiene ninguna dirección IPv6 global.
if ip6tables -F 2>/dev/null; then
  ip6tables -X
  ip6tables -A INPUT -i lo -j ACCEPT
  ip6tables -A OUTPUT -o lo -j ACCEPT
  ip6tables -P INPUT DROP
  ip6tables -P FORWARD DROP
  ip6tables -P OUTPUT DROP
elif [ -n "$(ip -6 addr show scope global 2>/dev/null)" ]; then
  echo "ERROR: hay IPv6 global y ip6tables no funciona"
  exit 1
fi

echo "Firewall configurado. Comprobando..."
if curl --connect-timeout 5 -s https://example.com >/dev/null 2>&1; then
  echo "ERROR: se puede llegar a https://example.com"
  exit 1
fi
echo "Bien: https://example.com no es accesible"
for url in https://api.anthropic.com https://index.crates.io/config.json; do
  if ! curl --connect-timeout 5 -s -o /dev/null "$url"; then
    echo "ERROR: no se puede llegar a $url"
    exit 1
  fi
  echo "Bien: $url es accesible"
done
