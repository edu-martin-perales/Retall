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
# Las IP se resuelven al ejecutar el script y se fijan en /etc/hosts: el DNS
# del CDN de crates.io alterna entre varias y, sin fijarlas, daría a ratos una
# que el firewall no permite. Si las fijadas dejan de responder, resuélvelas
# otra vez: sudo /usr/local/sbin/retall-firewall.sh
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

# El script nunca abre el firewall, ni siquiera un instante, y si algo falla el
# contenedor queda cerrado: con las reglas que ya había o sin red.
cerrado() {
  # Las políticas DROP solo las pone el paso 1, a la vez que sus reglas.
  local v6
  [[ "$(iptables -S OUTPUT)" == "-P OUTPUT DROP"* ]] || return 1
  [[ "$(ip6tables -S OUTPUT)" == "-P OUTPUT DROP"* ]] && return 0
  # Si ip6tables no funciona, vale no tener ninguna dirección IPv6 global.
  v6=$(ip -6 addr show scope global) && [ -z "$v6" ]
}
sin_red() {
  local interfaz
  echo "ERROR: el firewall no está puesto; se corta la red del contenedor" >&2
  for interfaz in /sys/class/net/*/; do
    interfaz=$(basename "$interfaz")
    [ "$interfaz" = lo ] || ip link set "$interfaz" down || true
  done
}
trap 'cerrado || sin_red' EXIT

# Las ejecuciones simultáneas esperan su turno.
exec 9>/run/retall-firewall.lock
flock 9

# 1. Reglas: todo cerrado salvo DNS, loopback y las IP de allowed-domains, que
#    en el arranque está vacío. Son siempre las mismas y cada tabla se aplica
#    de una vez. No se tocan nat ni mangle: ahí está el DNS interno de Docker.
ipset -exist create allowed-domains hash:net
iptables-restore <<'REGLAS'
*filter
:INPUT DROP [0:0]
:FORWARD DROP [0:0]
:OUTPUT DROP [0:0]
-A INPUT -p udp --sport 53 -j ACCEPT
-A INPUT -i lo -j ACCEPT
-A INPUT -m state --state ESTABLISHED,RELATED -j ACCEPT
-A OUTPUT -p udp --dport 53 -j ACCEPT
-A OUTPUT -o lo -j ACCEPT
-A OUTPUT -m state --state ESTABLISHED,RELATED -j ACCEPT
-A OUTPUT -p tcp --dport 443 -m set --match-set allowed-domains dst -j ACCEPT
-A OUTPUT -j REJECT --reject-with icmp-admin-prohibited
COMMIT
REGLAS
ip6tables-restore <<'REGLAS' || echo "AVISO: ip6tables no funciona"
*filter
:INPUT DROP [0:0]
:FORWARD DROP [0:0]
:OUTPUT DROP [0:0]
-A INPUT -i lo -j ACCEPT
-A OUTPUT -o lo -j ACCEPT
COMMIT
REGLAS
cerrado

# 2. Resuelve los nombres en un conjunto aparte. dig no lee /etc/hosts, así que
#    cada ejecución vuelve a preguntar al DNS.
ipset destroy allowed-nuevo 2>/dev/null || true
ipset create allowed-nuevo hash:net
MARCA="# retall-firewall"
fijadas=""
for dominio in "${DOMINIOS[@]}"; do
  echo "Resolviendo $dominio..."
  ips=$(dig +noall +answer A "$dominio" | awk '$4 == "A" {print $5}' | sort -u) || ips=""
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
    ipset -exist add allowed-nuevo "$ip"
    fijadas+="$ip $dominio $MARCA"$'\n'
  done <<< "$ips"
done

# 3. Con todos resueltos, cambia de una vez el conjunto permitido y fija esas
#    mismas IP en /etc/hosts, en lugar de las de la ejecución anterior. Docker
#    monta /etc/hosts: se puede reescribir, pero no sustituir (sed -i falla).
#    La copia previa hace que, si no se puede escribir (disco lleno, ulimit),
#    falle antes de cambiar nada.
otras=$(grep -v "$MARCA\$" /etc/hosts)
printf '%s\n%s' "$otras" "$fijadas" > /run/retall-hosts
ipset swap allowed-nuevo allowed-domains
cat /run/retall-hosts > /etc/hosts
ipset destroy allowed-nuevo

echo "Firewall configurado. Comprobando..."
if curl --connect-timeout 5 --max-time 10 -s https://example.com >/dev/null 2>&1; then
  echo "ERROR: se puede llegar a https://example.com"
  sin_red
  exit 1
fi
echo "Bien: https://example.com no es accesible"
for url in https://api.anthropic.com https://index.crates.io/config.json; do
  if ! curl --connect-timeout 5 --max-time 10 -s -o /dev/null "$url"; then
    echo "ERROR: no se puede llegar a $url"
    exit 1
  fi
  echo "Bien: $url es accesible"
done
