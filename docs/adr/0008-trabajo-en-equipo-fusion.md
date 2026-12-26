# ADR-0008: Trabajo en equipo con fusión a tres bandas al guardar

- Estado: Aceptado
- Fecha: 2026-12-26

## Contexto

Varios técnicos de una empresa quieren trabajar a la vez en la misma obra.
Las obras son ficheros `.sqlite` en una **carpeta de red** de la oficina y
cada guardado crea una revisión completa (ADR-0004). Hasta ahora solo se
avisaba de que otro tenía la obra abierta: si los dos guardaban, cada uno
creaba su revisión y los cambios no se juntaban. Se quiere que **todos
puedan tocar todo**.

## Decisión

- Al guardar, si hay revisiones del mismo presupuesto más nuevas que las que
  conocía esta ventana, se hace una **fusión a tres bandas**
  (`ppto_core::fusion`): base = revisión que se abrió, mío = pantalla,
  suyo = última revisión guardada por otro. El resultado se guarda como
  revisión nueva y pasa a la pantalla.
- La fusión es campo a campo sobre el JSON del presupuesto; las líneas del
  descompuesto se casan por el hijo y las mediciones por (padre, hijo).
- Si los dos cambian lo mismo distinto, se queda lo mío y se devuelve un
  conflicto que el usuario resuelve («Usar el de …» / «Dejar el mío»). Si
  uno borra y otro cambia, se conserva. Los conceptos que quedan sin
  definir se reponen para que la obra no quede rota.
- Los datos de la obra (GG, BI, IVA…) se juntan por clave.
- Cada minuto se mira si otro guardó, para avisar.

## Alternativas consideradas

- *Bloqueo por capítulos*: evita conflictos pero obliga a repartir y no es
  lo que se pidió.
- *Servidor central*: más trabajo y coste; la carpeta de red basta en la
  oficina. SQLite en red funciona con transacciones cortas y el modo de
  diario por defecto (no WAL).

## Consecuencias

- Al juntar se limpia el «deshacer» anterior solo si se cambia la pantalla.
- Cada fusión queda en la auditoría de la revisión («juntar»).
