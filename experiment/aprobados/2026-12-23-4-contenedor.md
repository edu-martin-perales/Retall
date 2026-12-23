# 4 · Contenedor: respuestas de la parada 4.3 (2026-12-23)

Lo aprobado, literal, es el contenido de `.devcontainer/` (sin `.env`) que entra en el commit de este paso.

1. **¿Has copiado propuesta-devcontainer/ en .devcontainer/?** «Copiados».
2. **El contenedor permite salir solo a api.anthropic.com, platform.claude.com, claude.ai, crates.io, index.crates.io y static.crates.io (puerto 443), más DNS a cualquier servidor. GitHub y npm quedan cerrados. ¿Lo apruebas?** «Aprobar». El DNS abierto viene del firewall de referencia y en teoría permitiría sacar datos por consultas DNS.
3. **Las instancias CLASS se montan en solo lectura en /datos/CLASS, pero también se ven con escritura en /workspace/judge/datos/instancias. ¿Qué hacemos?** «Dejarlo así»: el juez usa /datos/CLASS y comprueba las instancias con CLASS.sha256.
