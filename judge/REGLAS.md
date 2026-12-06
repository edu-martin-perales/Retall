# judge/REGLAS.md — Reglas de validez de retall v1

Autor: Edu. Congelado con judge/. Cada regla se comprueba sobre un pedido y una solución concretos.
Un fallo se informa como `ERROR <caso> <Rn> <motivo>`.

## Definiciones (no son reglas)

- Todas las medidas son enteros en la unidad u que declara el pedido. No hay coma flotante.
- Ejes: x en la dirección del ancho W y y en la dirección del alto H, con origen en una esquina de la plancha y hacia dentro (la esquina concreta la fija FORMATO.md).
- Corte horizontal: línea de y constante. Corte vertical: línea de x constante.
- Plancha: ancho W, alto H, márgenes mI (izquierdo), mD (derecho), mInf (inferior) y mSup (superior), 0 por defecto. Todas las planchas son idénticas.
- Área útil: U = [mI, W−mD] × [mInf, H−mSup]; Wu = W−mI−mD, Hu = H−mInf−mSup.
- Tipo de pieza i: ancho w_i, alto h_i, cantidad q_i, giro g_i ∈ {fija, giro90}.
- Colocación p: plancha k_p, tipo i_p, posición (x_p, y_p), girada r_p ∈ {no, sí}.
- Huella de p: a_p = w_i y b_p = h_i si r_p = no; a_p = h_i y b_p = w_i si r_p = sí. Rectángulo R_p = [x_p, x_p+a_p] × [y_p, y_p+b_p].
- K: kerf (ancho de corte). T: tipo de corte.
- Separados con K: p y q lo están si x_p+a_p+K ≤ x_q, o x_q+a_q+K ≤ x_p, o y_p+b_p+K ≤ y_q, o y_q+b_q+K ≤ y_p.
- Constantes: MAXMED = 1 000 000; MAXCANT = MAXPIEZAS = 100 000.

## Pedido (si falla, la entrada es inválida y no se juzga ninguna solución)

R1. El pedido declara una unidad no vacía. La unidad es solo una etiqueta: no hay conversiones.
R2. W, H, w_i y h_i están en [1, MAXMED]; mI, mD, mInf, mSup y K están en [0, MAXMED]; q_i está en [1, MAXCANT]; Σ q_i ≤ MAXPIEZAS.
R3. Wu ≥ 1 y Hu ≥ 1.
R4. Cada tipo i cabe en U en al menos una orientación permitida: (w_i ≤ Wu y h_i ≤ Hu), o (g_i = giro90 y h_i ≤ Wu y w_i ≤ Hu).
R5. T ∈ {libre, g2}. (g3 llega en la v1.1.)
R6. Los identificadores de tipo de pieza son únicos.

## Solución: estructura y recuento

R7. La solución declara n ≥ 1 planchas, numeradas 0..n−1, y cada plancha 0..n−1 contiene al menos una colocación.
R8. Cada colocación hace referencia a un tipo de pieza que existe en el pedido.
R9. Para cada tipo i, el número de colocaciones de tipo i es exactamente q_i.
R10. Si g_i = fija, ninguna colocación de tipo i tiene r_p = sí, aunque la pieza sea cuadrada.
R11. x_p e y_p son enteros en [0, MAXMED].

## Solución: geometría (todos los tipos de corte)

R12. Contención: mI ≤ x_p, x_p+a_p ≤ W−mD, mInf ≤ y_p y y_p+b_p ≤ H−mSup.
R13. Sin solape: para p ≠ q en la misma plancha, x_p+a_p ≤ x_q, o x_q+a_q ≤ x_p, o y_p+b_p ≤ y_q, o y_q+b_q ≤ y_p.
R14. Kerf: para p ≠ q en la misma plancha, p y q están separados con K. El kerf no se exige entre una pieza y el borde de U.

## Solución: guillotina de 2 etapas (solo T = g2)

R15. Cada plancha declara un árbol de corte cuya raíz es la región U.
R16. Cada nodo interno divide su región con cortes paralelos de lado a lado, en una sola orientación, en hijos [s_1, e_1], …, [s_m, e_m] a lo largo del eje que esos cortes delimitan, con m ≥ 2 (en la raíz basta m ≥ 1), s_1 = inicio de la región en ese eje, f − K ≤ e_m ≤ f, donde f es el fin de la región en ese eje, e_j > s_j y s_{j+1} = e_j + K. En el otro eje, cada hijo ocupa toda la región. Si e_m < f, hay un último corte en e_m: su kerf [e_m, e_m + K] cubre el sobrante [e_m, f] y no se exige que quepa en U. Con K = 0, e_m = f.
R17. Los nodos de profundidad 1 (la raíz) usan cortes horizontales y los de profundidad 2 usan cortes verticales.
R18. Ningún nodo interno está a una profundidad mayor que 2.
R19. Cada hoja es «pieza» o «desperdicio». La huella de una hoja «pieza» empieza en el inicio de la hoja en los dos ejes. En el eje que delimitan los cortes que crearon la hoja, su intervalo coincide con el de la hoja. En el otro eje no supera la hoja (recorte permitido). Si la raíz es una hoja, la huella coincide con U.
R20. Cada colocación de la plancha corresponde a exactamente una hoja «pieza», y cada hoja «pieza» a exactamente una colocación, con coordenadas idénticas.

## Solución: aprovechamiento

R21. La solución declara num y den enteros con num = Σ_p (a_p × b_p) y den = n × Wu × Hu exactamente, sin simplificar la fracción. Con los rangos de R2, num ≤ 10^17 y den ≤ 10^17, así que ambos caben en u64.

## Comprobación interna del juez (si falla, el error es del validador, no de la solución)

R22. Si R1–R21 se cumplen, n ≥ ⌈num / (Wu × Hu)⌉. Si no, el validador termina con `ERROR <caso> R22 fallo del juez`.
Nota: el validador solo comprueba la cota de área. Comparar con las cotas inferiores publicadas no es tarea del validador sino del ejecutor del juez (paso 3.8), porque necesita los datos de referencia de judge/datos/.

## Reglas de dominio (C9)

R23. Veta del material: se representa con g_i = fija y no tiene regla propia. No hay otras reglas de dominio en la v1.
