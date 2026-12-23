# Contenedor aislado de retall (docs/METODO.md, bloque 4).
#
# La versión de Rust es la de rust-toolchain.toml. Si cambias una, cambia la
# otra: con el firewall activo, rustup no puede descargar otro toolchain y
# post-start.sh se niega a seguir si no coinciden.
ARG RUST_VERSION=1.100.1
FROM rust:${RUST_VERSION}-bookworm

ARG USERNAME=agente
ARG USER_UID=1000
ARG USER_GID=1000

# jq (lo usan los hooks y el harness), sudo (solo para el firewall) y las
# herramientas de red que necesita init-firewall.sh.
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates curl dnsutils git iproute2 ipset iptables jq less procps sudo \
    && apt-get clean && rm -rf /var/lib/apt/lists/*

# Componentes y destino de rust-toolchain.toml, instalados al construir la
# imagen porque después no hay acceso a static.rust-lang.org.
RUN rustup component add clippy rustfmt rust-src rust-analyzer \
    && rustup target add wasm32-unknown-unknown \
    && rustup show

# Usuario no root. Es dueño del toolchain y de la caché de cargo; sudo solo
# le permite ejecutar el firewall.
RUN groupadd --gid "$USER_GID" "$USERNAME" \
    && useradd --uid "$USER_UID" --gid "$USER_GID" --create-home --shell /bin/bash "$USERNAME" \
    && mkdir -p "/home/$USERNAME/.claude" /workspace /logs /datos/CLASS \
    && chown -R "$USERNAME:$USERNAME" "/home/$USERNAME" /workspace /logs "$CARGO_HOME" "$RUSTUP_HOME"

# El firewall va en /usr/local/sbin con otro nombre porque la feature de
# Claude Code instala el suyo (más permisivo) en /usr/local/bin/init-firewall.sh
# y lo sobrescribiría. sudo no permite ejecutar el de la feature.
COPY retall-firewall.sh /usr/local/sbin/
COPY post-start.sh /usr/local/bin/
RUN chmod 0755 /usr/local/sbin/retall-firewall.sh /usr/local/bin/post-start.sh \
    && echo "$USERNAME ALL=(root) NOPASSWD: /usr/local/sbin/retall-firewall.sh" > "/etc/sudoers.d/$USERNAME-firewall" \
    && chmod 0440 "/etc/sudoers.d/$USERNAME-firewall"

ENV DEVCONTAINER=true
WORKDIR /workspace
USER $USERNAME
