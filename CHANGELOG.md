# Registro de cambios

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/);
versionado [semántico](https://semver.org/lang/es/).

## [Sin publicar]

### Añadido
- **Trabajo en equipo en la misma obra** (carpeta de red): al guardar, si un compañero guardó después de que usted abriera, se juntan sus cambios con los suyos (fusión a tres bandas por campo, por línea del descompuesto y por medición). Lo que los dos cambiaron distinto se elige en la ventana «Cambios de compañeros juntados» («Usar el de …» / «Dejar el mío»); lo borrado por uno y cambiado por otro se conserva. Aviso cada minuto cuando otro guarda la obra abierta.

## [0.1.0-alpha.98] - 2026-12-25

### Cambiado
- **Las persianas de la ficha se recuerdan** al pasar de una partida a otra: «Coste → Venta», «Texto descriptivo» y «Parecidas en obras anteriores» siguen abiertas o recogidas como se dejaron.

### Añadido
- **Clic derecho en los textos** de la ficha (resumen, texto descriptivo y código): Cortar, Copiar, Pegar y Seleccionar todo, además de los atajos.
- **Descuento en la ficha del material de tarifa**: «PVP − descuento % fabricante = neto», con el descuento editable allí mismo (vale para todo el fabricante o grupo).

## [0.1.0-alpha.97] - 2026-12-22

### Corregido
- **Actualizar ya no corta el conector de Claude**: el instalador cerraba `ppto-mcp.exe` y Claude Desktop se quedaba sin «presupuestos» hasta reiniciarlo. Ahora aparta el ejecutable en uso y copia el nuevo; el conector abierto sigue funcionando y la versión nueva se carga al reiniciar Claude Desktop.

## [0.1.0-alpha.96] - 2026-12-22

### Añadido
- **Juntar varias fuentes en una obra**: soltar un BC3 o una obra `.sqlite` sobre una obra abierta con contenido pregunta «Añadir a esta obra» o «Abrir como obra aparte»; también en Archivo → Importar. Los capítulos se añaden al final con las reglas de pegar entre obras (lo igual se reutiliza, lo que choca entra con código nuevo, los recursos usan los precios de esta obra) y cada añadido se deshace de una vez.

## [0.1.0-alpha.95] - 2026-12-20

### Cambiado
- **Barra superior con PEM y venta**: junto al PEM se ve siempre la venta de la obra sin IVA (con el margen propio de cada partida, las ventas bloqueadas y el descuento comercial). Se actualiza al cambiar los GG y BI.

### Pruebas
- Código de la partida: pruebas de la interfaz que escriben en el campo (Intro cambia, Esc y vacío no), del código no válido u ocupado y del «Código» en el menú del árbol.

## [0.1.0-alpha.94] - 2026-12-17

### Cambiado
- **Código de la partida editable a la vista**: en la ficha de la partida el código es un campo; se escribe el nuevo y Intro (o salir del campo) lo cambia en todo el presupuesto; Esc lo deja como estaba. En el árbol, el clic derecho en una partida trae también «Código» (antes solo en capítulos).

## [0.1.0-alpha.93] - 2026-12-11

### Seguridad
- Dependencias: serde_json 1.0.157 (avisos RUSTSEC-2026-0649, 0650 y 0659) y serde 1.0.230 (la 1.0.229 fue retirada).

### Añadido
- **EICI PCI no industrial de Madrid 2026** (OCA Global, sin IVA): memorias inspeccionables de 218,41 € (una instalación) a 642,45 € (ocho o más); proyectos por instalaciones y superficie, de 449,71 € a 1.027,92 €; presión diferencial 163,40 €; segunda visita 303,70 €.

## [0.1.0-alpha.92] - 2026-12-05

### Añadido
- **EICI RITE y tasa frigorífica públicas de Madrid 2026**: tarifas publicadas de OCA Global (memoria 66,43 €; memoria con primario frigorífico 128,29 €; proyectos por kW y por viviendas; primario 146,74 €; segunda visita 293,69 €, sin IVA) y tasa del registro de instalaciones frigoríficas 36,64 € (tarifa 9.17). Mandan sobre los valores del baremo.

### Añadido
- **Baremo sencillo de legalización**, editable por el usuario: coste de la jornada del ingeniero y jornadas por documento (memoria/proyecto, RITE/PCI; fijas + por cada 100.000 € de PEM, al alza), o % del PEM con mínimo. En cada expediente se elige cobrar por jornadas o por % del PEM. El baremo detallado por tareas queda como «avanzado». La plantilla nueva sale con el sencillo.

## [0.1.0-alpha.91] - 2026-12-04

### Corregido
- **Legalización sin baremo propio**: aplica igualmente las tasas, EICI y visado públicos del año; en modo sencillo el semáforo sale en rojo con el motivo y un botón para crear la plantilla del baremo (antes salía a 0 € sin explicar por qué).

### Añadido
- **Comunitat Valenciana** en la legalización: RITE por comunicación de la instaladora (procedimientos 450, G22742 y G94685 de la sede de la Generalitat). Tasa, inspección inicial y procedimiento de PCI no industrial por confirmar (la Ley 20/2017, art. 20.1-4, no trae concepto para comunicaciones): el programa avisa y deja el semáforo en naranja.

## [0.1.0-alpha.90] - 2026-12-04

### Añadido
- **Legalización en Galicia**: presenta la empresa instaladora en la sede de la Xunta (IN622B RITE, IN620C PCI). Tasas 2026 por fórmula: RITE 25 € + 0,6 €/kW (32.19.08), PCI 25 € + 0,01 €/m² (32.19.11) y regularización +35 % (32.19.82). Inspección inicial RITE solo con más de 5.000 kW en calor o 1.000 kW en frío (Orden de 24/02/2010, art. 6.1). Las tasas por fórmula y el recargo de regularización sirven para cualquier comunidad desde su fichero de datos.

## [0.1.0-alpha.89] - 2026-12-04

### Cambiado
- **Legalización en el País Vasco**: sin tasa de registro (declaración responsable; DL 1/2025, arts. 129 y 132, pág. 44-45) ni inspección inicial de OCA en RITE ni en PCI no industrial; memoria hasta 70 kW y proyecto por encima. El paso «Tasas» lo explica con su norma y ya no queda en «Revisar».

## [0.1.0-alpha.88] - 2026-12-03

### Añadido
- **Legalización en modo sencillo** (para quien no es ingeniero) o **experto**, a elegir y recordado: preguntas en palabras llanas, el programa decide memoria o proyecto, lo explica en una frase con el precio y pone un semáforo (verde, naranja con motivo, rojo «consultar con ingeniería» sin dejar crear la partida). Sin horas ni márgenes a la vista. Casuística: nueva o existente (regularización: tasa doble en Andalucía, acta de OCA en Aragón), solo extintores y luces, campana de cocina, control de humos y compensación de sector o recorridos (memoria inspeccionable en Madrid), nº de sistemas automático; en RITE, viviendas, sala de máquinas, gas refrigerante por el edificio (primario frigorífico en expansión directa: RSIF y EICI con primario frío; no en aire-agua ni enfriadoras) y su refrigerante; máquina de frío por tipo (expansión directa, aire-agua monobloc o enfriadora, aerotermia bibloc) con la carga de gas frente al límite del RSIF (art. 2.2, 2.3.c, 2.5, 21.5 y 21.6); modificación de expediente.

### Añadido
- **Legalización por comunidades**: Madrid, Aragón, Castilla-La Mancha, Andalucía, Cataluña y País Vasco, con sus reglas (quién presenta y dónde, inspección inicial, visado, norma) y sus **tasas públicas por año** en ficheros de datos con la fuente (Madrid, Castilla-La Mancha y Andalucía 2026). Las tasas del año sustituyen a las del baremo; fuera de Madrid no hay EICI. Nuevo paso «Comunidad y trámite».
- **Derechos de visado del COGITIM** con su tabla pública (tramos acumulativos sobre el PEM, mínimos de 30 € y 50 €): proyecto y dirección de obra por el mismo importe.

### Cambiado
- **Legalización PCI (Madrid)**: la detección voluntaria ya no obliga a proyecto (decide el uso, Orden de 12/03/2014 art. 4.2). La presión diferencial con memoria pide memoria inspeccionable, y el paso de inspección explica todos los casos (Res. 14/11/2014 y 11/04/2019).

## [0.1.0-alpha.87] - 2026-12-03

### Añadido
- **Legalización paso a paso**: arriba de la ventana, cada paso (uso, documento exigido, inspección inicial, PEM, horas, desplazamientos, tasa/EICI/visado, documentación, resultado) con su estado, el porqué y la norma con página; botón para pasar a proyecto o memoria. PCI docente con todas las condiciones de la tabla 1.1 del DB SI 4. Una sola BIE de 25 mm admite memoria. Visado opcional (declaración responsable).

## [0.1.0-alpha.86] - 2026-12-03

### Seguridad
- calamine 0.38 → 0.39 (RUSTSEC-2026-0628: un .xls/.xlsb/.ods manipulado podía colgar el programa al leerlo).

### Cambiado
- **Legalización**: el PEM de la instalación se ve siempre arriba, con dos opciones: del presupuesto (capítulos marcados) o forzado a mano, para ofrecer la legalización aparte. En PCI ya no aparece nada de RITE ni de frigoríficas (RSIF, registro frigorífico, circuito primario), ni en la ventana ni en el cálculo.

## [0.1.0-alpha.85] - 2026-12-02

### Añadido
- **Búsqueda por significado** en la memoria de obras anteriores, en local y sin enviar nada fuera: con el modelo *potion-multilingual-128M* (MIT), que se descarga una vez desde el panel, encuentra partidas que dicen lo mismo con otras palabras y lo marca con su %. Nuevo crate `ppto-semantica` (tokenizers y safetensors, Apache-2.0). Los vectores de la biblioteca se guardan en caché. `buscar_biblioteca` (MCP) también lo usa.

## [0.1.0-alpha.84] - 2026-12-02

### Añadido
- **Memoria de obras anteriores** en la partida: propone las partidas parecidas de la biblioteca por palabras, unidad, código o referencia y datos técnicos (DN, medidas, kW, m3/h, PN, espesor, refrigerante, material), con % de parecido, semáforo, lo que coincide y lo que no, y el precio de hoy. «Usar» pega su descompuesto y aprende la elección. `buscar_biblioteca` (MCP) también la devuelve.

## [0.1.0-alpha.83] - 2026-12-01

### Añadido
- **Abrir soltando el fichero en la ventana**, como en Presto: una obra `.sqlite`, un `.bc3` (obra nueva) o el Excel de un ciego. Si hay cambios sin guardar, pregunta antes.

## [0.1.0-alpha.82] - 2026-12-01

### Añadido
- **Arrastrar como en Presto**: pinchar y arrastrar líneas del descompuesto para reordenarlas o llevarlas a otra partida del árbol, y varias a la vez (elegidas con Mayús/Ctrl+clic); en el árbol, mover varias partidas elegidas de una vez. Un solo deshacer por arrastre.

## [0.1.0-alpha.81] - 2026-12-01

### Añadido
- **Compuestos como en Presto**: un recurso (material, mano de obra, maquinaria…) al que se le añaden líneas pasa a ser compuesto; conserva su tipo y su precio es la suma de su descompuesto. En el BC3 sale con su tipo y su ~D y vuelve igual al importarlo (antes se importaba como partida).
- **Entrar en cualquier línea** con doble clic, **→** o Alt+↓, y **subir** con ⬆, Alt+↑ o Retroceso; **ruta** clicable Obra › Capítulo › Partida › Compuesto.
- **Cambiar la naturaleza** desde un desplegable en cada línea y en lo abierto: recursos, compuestos y subpartidas (mano de obra, material, maquinaria, subcontrata, otros o partida).

## [0.1.0-alpha.80] - 2026-11-28

### Cambiado
- El Excel para Presto de la oferta ya no lleva la hoja «Resumen»: solo el listado de partidas, sin GG, BI, descuento ni IVA.

## [0.1.0-alpha.79] - 2026-11-28

### Añadido
- **Excel para Presto con la oferta**: al generar el PDF se guarda al lado un `.xlsx` con el formato del listado «Presupuesto y mediciones» de Presto (capítulos, partidas, texto, mediciones, CanPres, PrPres, ImpPres con fórmulas) y una hoja «Resumen», con los mismos precios y totales que el PDF, para que el cliente lo meta en su programa. Casilla en el perfil del PDF (marcada por defecto) y Archivo → Exportar → «Excel para Presto (oferta)…».

## [0.1.0-alpha.78] - 2026-11-27

### Añadido
- **Petición de precios a proveedores** (Informes): lo que está sin precio en la obra, por proveedor o por tipo de producto (recuperadores, rejillas, VRF…), con la cantidad total. Cada proveedor recibe un Excel solo con su alcance y las variantes que se elijan del árbol, con celdas para rellenar; el correo se abre en Outlook con el Excel adjunto, sin enviarse (o como borrador `.eml`).
- Asignar el proveedor a líneas sin proveedor desde la petición (queda como origen del precio).
- Biblioteca: campo «Suministra» de cada fabricante (tipos de producto a los que pedir precio).

## [0.1.0-alpha.77] - 2026-11-27

### Añadido
- Contradictorios **«Sustituye a…»**: un contradictorio puede anular, en todo o en parte, partidas del contrato. Aprobado, la partida baja su cantidad contratada y el contradictorio sale neto (nuevo − anulado); sin partidas propias es negativo.

### Cambiado
- En las certificaciones, los contradictorios van en su bloque «Contradictorios» y solo se cobran aprobados, a origen desde la certificación en que se aprueban (los pendientes y rechazados se ven pero no suman). Uno ya cobrado no se desaprueba sin reabrir la certificación.

## [0.1.0-alpha.76] - 2026-11-26

### Añadido
- **Pantalla de inicio** al arrancar sin obra: obras recientes con cliente, estado de la oferta y fecha; nuevo, abrir e importar ciego. Opción «Abrir siempre la última obra al arrancar».

### Cambiado
- El programa ya no arranca con el ejemplo sintético. El ejemplo se abre desde Ayuda o la pantalla de inicio, con una franja «EJEMPLO — datos inventados»; guardarlo pide siempre un nombre nuevo.
- Claude (MCP) no valora el ejemplo ni un presupuesto vacío: pide abrir la obra real.

## [0.1.0-alpha.75] - 2026-11-26

### Cambiado
- Manual y ayuda (F1): apartados nuevos «11. Seguimiento de obra y certificaciones» y «12. Legalización»; los planos e IFC pasan a «Crear o abrir una obra» y los varios agentes a «Trabajar con Claude». La ayuda pinta los subapartados como títulos.

### Añadido
- **Excesos de medición** en las certificaciones de obra: lo medido por encima de lo contratado pasa a una partida EX-código (mismo precio) en el capítulo «Excesos de medición»; la partida se queda en el 100 %. Sin aprobar no se cobra; aprobado (con fecha, referencia y motivo) se cobra a origen en la certificación abierta o la siguiente; rechazado no se cobra. Aviso al pasar del umbral (10 % por defecto, configurable por obra). En PDF, Excel y coste real.

### Cambiado
- Las certificaciones con partidas por encima del 100 % ya no cobran el exceso hasta aprobarlo (antes lo sumaban a la partida).

## [0.1.0-alpha.74] - 2026-11-25

### Añadido
- **Varios agentes (Claude, ChatGPT/Codex)**: cada propuesta lleva su autor (del cliente MCP o `PPTO_AUTOR`); las propuestas de agentes distintos para la misma partida conviven y se marcan como desacuerdo (al aceptar una, la otra queda rechazada; «Aceptar N» no las toca); herramienta `comentar_propuesta` (de acuerdo, en contra o comentario) y `ver_propuestas` con autores, comentarios y desacuerdos. Guía para conectar Codex en `docs/mcp.md`.

## [0.1.0-alpha.73] - 2026-11-24

### Añadido
- **Certificaciones del cliente (pedido a origen)**: importar la proforma del cliente (pedido y cantidades a origen), certificación de cada mes con lo que se factura (origen − anterior, también en negativo), avisos (líneas que bajan, excesos sobre el pedido, cambios de precio, facturas y abonos que no cuadran), proforma del cliente rellena en su mismo Excel y detalle de la factura en Excel.

## [0.1.0-alpha.72] - 2026-11-20

### Añadido
- **Elegir varias partidas en el árbol** (Ctrl + clic, Mayús + clic, Esc): suma, mover o copiar a otro capítulo, excluir/incluir y quitar, de una vez y con un solo deshacer; si una falla, no se hace ninguna.
- **Sustituir en todo el presupuesto**: un recurso por otro (o una partida por otra) en todas las partidas, con la misma cantidad (si ya estaba, se suman).

## [0.1.0-alpha.71] - 2026-11-20

### Añadido
- **Cambiar el código** de un capítulo, partida o recurso (clic derecho → «Código»): cambia en todas sus líneas, mediciones y en el seguimiento, con deshacer.
- **Renumerar capítulos** (clic derecho en el nombre de la obra): C01, C02… y subcapítulos C01.01…, por orden; se pueden intercambiar códigos sin conflictos.

## [0.1.0-alpha.70] - 2026-11-20

### Añadido
- **Modelos IFC (BIM)** en `leer_plano`: elementos de instalaciones por clase, tipo, tamaño y planta, con uds y metros de conducto y tubería (de las propiedades o de la extrusión de la geometría), otros elementos por clase y m² de espacios por planta. IFC2x3 e IFC4 en texto; lector propio, sin dependencias.

## [0.1.0-alpha.69] - 2026-11-20

### Añadido
- **Legalización: visita y jornada propias de las memorias.** El baremo admite horas de visita a obra para memorias (0 = como en proyectos) y horas por jornada para memorias (0 = sin redondeo a jornadas), para que una memoria pequeña no se redondee a jornadas completas como un proyecto.
- **Importar baremo…** en la ventana de legalización: trae un `legalizacion.json` (de un compañero o de Claude) y cada año que trae sustituye al mismo año del baremo propio.

## [0.1.0-alpha.68] - 2026-11-19

### Añadido
- **Precios ciertos y estimados en la biblioteca**: cada PVP lleva su origen (cierto, revisado, estimado) y su fuente. Las tarifas cargadas cuentan como ciertas; lo que sube una obra, como revisado (cierto si el recurso tiene oferta registrada); lo de una base, como revisado.
- Claude (MCP) `guardar_precios`: guarda precios sueltos (consultas a Saltoki Online, web o tarifa de un fabricante, ofertas) en la tarifa del año sin borrar el resto, con su fuente y origen, para que la base común crezca.
- La comprobación antes de valorar dice cuántos PVP de la biblioteca son ciertos, revisados y estimados, y avisa de los materiales de la obra con PVP estimado.

## [0.1.0-alpha.67] - 2026-11-19

### Cambiado
- **Materiales siempre a PVP con descuento**: el asistente propone el material de catálogo de fabricante o distribuidor (Saltoki, etc.) a PVP con fabricante, grupo y descuento, como los recursos de Daikin («Tarifa SALTOKI/COBRE: PVP 11,04 € − 70 % = 3,31 € neto»), y nunca a neto. `proponer` y `proponer_lote` avisan de los materiales que quedarían a neto sin tarifa (salvo los marcados «(estimado)») para que se vuelvan a proponer a PVP.

## [0.1.0-alpha.66] - 2026-11-19

### Añadido
- **Claude propone cambios de la obra** (MCP `proponer_cambios`): además de precios, puede proponer quitar partidas o capítulos que no proceden, cambiar la cantidad de una partida (con o sin líneas de medición), rehacer su resumen, texto descriptivo o unidad y moverla de capítulo. Van en una sola propuesta que se acepta o rechaza entera en «Propuestas IA», con la lista de cambios y el PEM antes y después; se deshace con Ctrl+Z y no entra en «Reaplicar aceptadas».

### Corregido
- **Hoja de medición**: no se podía escribir en el comentario ni en la fórmula de una línea (se perdía lo tecleado en cada fotograma). Ahora son celdas como las de cantidades: se confirma con Intro o al salir.

## [0.1.0-alpha.65] - 2026-11-19

### Añadido
- **Planos DWG**: `leer_plano` convierte el DWG a DXF en la misma carpeta con LibreDWG (`dwg2dxf.exe` junto a `ppto-gui.exe`, en el PATH o en `PPTO_DWG2DXF`) y lo lee; si ya hay un DXF más nuevo al lado, usa ese. LibreDWG no se distribuye con el programa: se descarga aparte (GPL-3, compatible). Sin él, explica cómo conseguirlo o guardar el plano como DXF.

## [0.1.0-alpha.64] - 2026-11-18

### Añadido
- **Dónde dejar los documentos de la obra**: estructura de la carpeta de documentos (01 Proyecto, 02 Mediciones, 03 Planos, 04 Ofertas, 05 Cliente). En «Datos de la obra»: **?** con lo que va en cada una, «Crear carpetas» y resumen de lo que hay, con avisos (vacías, ficheros sueltos, DWG sin DXF). Claude ve la misma estructura y lee primero el proyecto, luego mediciones y planos.

### Añadido
- **Planos DXF** (MCP `leer_plano`): Claude lee los planos DXF de la carpeta de documentos de la obra: bloques insertados por nombre y capa (cuántos detectores, BIE, extintores, rejillas…), los textos de leyendas y rótulos y, para un bloque, la distancia de cada uno al más cercano (mín., mediana, máx.) y la superficie que ocupan, para comprobar la medición y las coberturas. Lector DXF propio (texto, sin dependencias); los DXF binarios y los DWG no se leen.

### Añadido
- **Comparar con obras parecidas** (Obra → «Comparar con obras parecidas…»): ratios de la obra (PEM €/plaza, €/m², horas de mano de obra por plaza o vivienda, importe por grupo de capítulo y reparto de costes) frente a la mediana, mínimo y máximo de las obras del mismo tipo y tamaño parecido; en rojo lo que se aparta más de un 25 %, con «Ir» al capítulo. Si hay 3 o más adjudicadas, solo cuentan esas.
- **Huella de cada obra en la biblioteca compartida**: al guardar una obra con especialidad y datos de la obra se guarda su tipo, ficha, PEM, importes por grupo de capítulo, costes por naturaleza y horas por oficio, con quién y cuándo. «Estado de la oferta» (ofertada, adjudicada, perdida) en Datos de la obra; las contratadas cuentan como adjudicadas.
- Claude (MCP): `comparar_obras`, antes de dar una oferta por buena.

## [0.1.0-alpha.63] - 2026-11-18

### Añadido
- **Datos de la obra** (Obra → «Datos de la obra…», antes «Datos del edificio»): además de la ficha del edificio, obra, dirección, municipio, cliente, a la atención de, promotor, referencia y **carpeta de documentos** (planos, memorias, cálculos), que se guardan con la obra. Nuevos campos de superficie construida y útil totales. El PDF toma de aquí obra, dirección, cliente, atención y referencia, y lo que se escribe en el PDF vuelve aquí.
- **Claude lee los documentos de la obra** (MCP): `ver_datos_obra`, `documentos_obra` (lista la carpeta y qué se puede leer), `leer_documento` (PDF, Word, Excel, CSV y TXT, por trozos; solo dentro de la carpeta de la obra) y `proponer_datos_obra`. Lo que propone sale en azul en «Datos de la obra», con su fuente, y se acepta o descarta uno a uno o todo junto. La obra activa que lee la IA lleva ya los datos de la obra.
- **Automático si hay documentos**: al conectarse a la obra, si tiene carpeta de documentos y faltan datos, Claude los lee y los propone antes de valorar. En «Datos de la obra», el botón «✨ Que Claude los rellene con los documentos» deja el encargo en el panel del asistente.

### Añadido
- «Precios → Comprobar antes de valorar…» (y al importar un ciego): lee la obra y dice si están los recursos para sacar los precios. Por fabricante: tarifa en la carpeta de tarifas o en la biblioteca, descuento en la obra o en la biblioteca, y nombres parecidos (el mismo fabricante con otro nombre). Marcas conocidas que se nombran en partidas sin precio sin tarifa o sin descuento. Materiales con neto fijo, con PVP distinto del de la biblioteca y recursos a 0 €. De lo que falta a lo que está bien; se puede copiar.
- Claude (MCP): herramienta `comprobar_recursos`, el primer paso antes de valorar.
- **Ayuda dentro del programa**: Ayuda → «Manual…», el botón **?** de la barra o **F1** abren el manual (`docs/manual.md`, el mismo que se publica) con índice por apartados y búsqueda.
- Manual al día: comprobar antes de valorar, valorar a mano (buscador, atajos, varias líneas, kits), carpeta de tarifas y 🖹, biblioteca compartida, partida incluida, PDF con importe sin IVA y plantilla propia.

## [0.1.0-alpha.62] - 2026-11-16

### Cambiado
- **PDF: la portada muestra el importe sin IVA** («Importe (IVA no incl.)», base imponible = PEM + GG + BI). El total con IVA sigue en el resumen final.
- **PDF: «A la atención de» en la portada**, bajo el cliente (constructora). Nuevo campo en la ventana del PDF; al elegir un cliente de la lista se rellena con su contacto. Se guarda por obra con el resto de datos.

### Añadido
- **Partida «Incluida»** junto a «Excluida»: conserva medición y descompuesto, no suma en el capítulo y sale «INCLUIDO» en PDF y Excel (p. ej. legalizaciones de un expediente único). Excluida e incluida son excluyentes. Se guarda en la obra (migración 0014); en BC3 viaja como factor 0, igual que la excluida, y al reimportar se lee como excluida.

## [0.1.0-alpha.61] - 2026-11-15

### Corregido
- PDF: el importe en letra es el del presupuesto sin IVA («…, IVA no incluido»), no el total con IVA.

## [0.1.0-alpha.60] - 2026-11-13

### Cambiado
- Lo que entra en la obra desde una base de precios, otra obra (Ctrl+V), un kit o «Emparejar» se pone al día con la biblioteca: los recursos nuevos con tarifa y referencia toman el PVP de la biblioteca y, si la obra no tiene descuento para su fabricante, el de la biblioteca. Los recursos que ya estaban en la obra no cambian. Se deshace junto con la copia.

## [0.1.0-alpha.59] - 2026-11-13

### Añadido
- 🖹 en los materiales con tarifa (descompuesto): abre la tarifa del fabricante de la carpeta de tarifas en la página donde aparece su referencia (con Edge o Chrome; si no, con el visor del sistema). Busca de la vigente a la más antigua; «E22» no casa con «E220» y da igual «ICTF-41» que «ICTF41».
- El texto de cada PDF se lee la primera vez y se guarda al lado (`<tarifa>.paginas.json`); se vuelve a leer solo si el PDF cambia.

## [0.1.0-alpha.58] - 2026-11-12

### Añadido
- Kits: grupos de líneas de descompuesto que se repiten (p. ej. «Toma de fancoil»). Se guardan desde el descompuesto (elegir líneas, botón derecho → «Guardar como kit…») en la biblioteca compartida, con quién y cuándo.
- Al añadir una línea, el buscador ofrece los kits («kit …») de dos formas: como líneas sueltas (multiplicadas por la cantidad) o como subpartida (se crea una vez por obra y se reutiliza).
- Ventana Biblioteca: sección «Kits» con sus líneas, precio, último cambio y botón para borrar.

## [0.1.0-alpha.57] - 2026-11-12

### Añadido
- Descompuesto: selección de varias líneas como en Presto (clic, Mayús+clic para un bloque, Ctrl+clic para sueltas). Ctrl+C las copia y Ctrl+V las pega en otra partida, también en otra ventana del programa; si una línea ya está, pregunta si sumar la cantidad o dejarla. Supr quita las elegidas.
- Menú con el botón derecho en el código de la línea: copiar, «Copiar a varias partidas…» (lista con filtro y casillas) y quitar. Cada pegado se deshace de una vez.
- Las subpartidas del descompuesto se abren con el botón «→».

## [0.1.0-alpha.56] - 2026-11-12

## [0.1.0-alpha.55] - 2026-11-12

### Añadido
- **Valorar a mano más rápido**.
  - «+ Añadir línea» (también **Ctrl+L** o **Insert**) abre un buscador
    único: lo que ya está en la obra, los artículos de las tarifas de la
    biblioteca de precios (con PVP − descuento = neto y la tarifa de la que
    sale) y las tarifas de subcontrata. Busca por palabras sueltas y sin
    tildes («vfc 250»); **↑/↓** para elegir, **Intro** o doble clic para
    añadir. Un artículo de tarifa entra como material con su PVP, grupo,
    referencia y descuento (el de la obra si ya lo tiene).
  - **Ctrl+D** o «Copiar descompuesto anterior»: añade a la partida las
    líneas de la partida anterior con descompuesto.
  - **Ctrl+Mayús+↑**: partida anterior sin precio (Ctrl+Mayús+↓, la
    siguiente).

### Añadido
- **Carpeta de tarifas** (Biblioteca → «Carpeta de tarifas»): la carpeta
  compartida con los documentos de tarifa de cada fabricante, única fuente
  de los PVP.
  - El programa pide la carpeta y explica cómo deben estar los ficheros: una
    carpeta por fabricante (en mayúsculas, como en los materiales) y cada
    tarifa en PDF o Excel con el nombre empezando por su fecha `AAAA-MM`
    («KOOLAIR\\2026-05 Tarifa KOOLAIR.pdf»); la más reciente es la vigente.
  - «Añadir tarifa…»: se elige el fabricante, la fecha y el fichero, y se
    copia a su carpeta con el nombre correcto (sin sobrescribir).
  - Lista la tarifa vigente de cada fabricante (con botón para abrirla) y
    avisa de los ficheros que no siguen las normas.

## [0.1.0-alpha.54] - 2026-11-12

### Añadido
- **Qué significa cada color**, al pasar el ratón: en el árbol (partidas y
  capítulos en rojo, naranja o tachados), en la búsqueda, en el recuento
  «sin valorar / incompletas» y en la confianza de las propuestas de la IA.

## [0.1.0-alpha.53] - 2026-11-12

### Añadido
- **Biblioteca de precios compartida entre varias personas**.
  - Biblioteca → «Compartir en una carpeta…» (OneDrive, Teams, red): cada
    persona guarda sus cambios en su propio fichero
    (`biblioteca.<usuario>.json`) y nunca en el de otra, así que no hay
    copias en conflicto. La primera vez se copia allí la biblioteca local.
  - Al leer se juntan todos los ficheros de la carpeta: de cada dato
    (descuento de un grupo, PVP de una referencia, oferta, datos del
    fabricante, subida estimada, equivalencia) gana el cambio más reciente.
    Cada cambio lleva fecha, hora y usuario; las partidas se suman.
  - La ventana de la biblioteca muestra el último cambio de cada fabricante
    (quién y cuándo).
  - **Al guardar una obra**, si tiene PVP o descuentos que la biblioteca no
    tiene o tiene distintos, pregunta si se pasan a la biblioteca (sin
    tocar el resto de la tarifa).
  - **Al abrir una obra**, si la biblioteca tiene PVP o descuentos
    distintos (p. ej. los que ha actualizado un compañero), lo avisa con la
    lista y quién y cuándo los cambió; la obra cambia solo si se acepta.

## [0.1.0-alpha.52] - 2026-11-12

### Corregido
- **Subcontratas al importar un BC3**: FIEBDC-3 no tiene tipo de subcontrata
  y se exportan como material; al volver a leerlas (p. ej. una base de
  precios en BC3) quedaban como material y la partida con material y
  subcontrata de mano de obra salía en naranja («falta mano de obra»). Ahora
  un recurso de tipo 3 con código `SUB.…` o resumen «Subcontrata…» se lee
  como subcontrata.

## [0.1.0-alpha.51] - 2026-11-12

### Corregido
- **Ciego en Excel sin fila de cabecera**: un listado completo de Presto
  (Código, Nat, Ud, Resumen, Comentario, N, Longitud, Anchura, Altura,
  Parcial, CanPres, PrPres, ImpPres) exportado sin la fila de títulos no se
  reconocía. Ahora se deducen las columnas por su contenido, se leen los
  «Total CÓDIGO» de la columna Parcial y las líneas de medición.

## [0.1.0-alpha.50] - 2026-11-12

### Corregido
- **BC3 con descuentos a la vista: cuadra al céntimo con la obra en Presto**.
  Presto calcula cada línea de descuento con la base redondeada y, cuando
  había un porcentaje intermedio (accesorios %AC30) antes de otros recursos
  con descuento, el ajuste de redondeo solo cubría el primer tramo: en la
  una obra real el BC3 salía unos 90 € por debajo. Ahora hay un ajuste por tramo
  (`AJ.REDONDEO`, `AJ.REDONDEO2`…), delante de cada porcentaje, y el PEM del
  BC3 es el de la obra. Al importarlo, los ajustes se quitan.
- **BC3 para Presto antiguo (códigos de 12)**: los recursos con tarifa cuyo
  código tenía justo 12 caracteres (p. ej. `M.SP.IRT6400`, `M.TRX.VFC250`)
  salían a neto, sin línea de descuento, porque `<código>%` no cabía. Ahora
  se acortan para que quepa y se ven PVP y descuento como los demás.

## [0.1.0-alpha.49] - 2026-11-12

### Añadido
- **Presupuestos recientes**. El programa recuerda los 10 últimos
  presupuestos abiertos o guardados.
  - Archivo → «Abrir reciente» los lista (nombre y carpeta; el que ya no
    existe sale en gris) y permite vaciar la lista.
  - La ventana «Nuevo presupuesto» ofrece los 5 últimos para seguir con uno.
  - «Abrir…» empieza en la carpeta del último.
  - Se guardan en `recientes.json` de la carpeta de configuración.

## [0.1.0-alpha.48] - 2026-11-10

### Añadido
- **Bases de precios: todas a la vez**. En el desplegable de bases, «Todas a
  la vez (N)» junta todas las de la lista como si fueran una.
  - Es como se abre la ventana en las obras de varias especialidades (p. ej.
    garaje + PCI: la de garaje, la de PCI y la general).
  - Buscar, arrastrar, copiar, Ctrl+B y Emparejar trabajan sobre todas.
  - Una columna dice de qué base viene cada concepto.
  - Si un código está en varias, vale el de la base de la especialidad antes
    que el de la general; lo mismo con los descuentos.

## [0.1.0-alpha.47] - 2026-11-10

### Añadido
- **Ofertas con varias especialidades** (p. ej. clima y PCI). En «Nuevo
  presupuesto» se marcan las que entran y se sigue con todas.
  - Bases de precios ofrece las bases de todas ellas y las generales.
  - La ficha del edificio junta sus campos.
  - Se guardan con la obra.
- **Elegir capítulos al empezar desde cero**: en el segundo paso se ve la
  lista de capítulos de cada plantilla (todos marcados) y se quitan los que no
  entran.
  - Con varias especialidades, cada una lleva su prefijo para que los códigos
    no choquen: CCL01 y PCL01.01, CPCI01 y PPCI01.01.
  - El resumen del capítulo empieza por la especialidad.

## [0.1.0-alpha.46] - 2026-11-10

### Añadido
- **Arrastrar desde la base al descompuesto**: con la ventana Bases de precios
  abierta, se coge un concepto por su código o su resumen y se suelta sobre el
  precio descompuesto de la partida. Entra en la obra con su descompuesto y
  descuentos, y como línea con cantidad 1. También una partida, que queda como
  subpartida. La zona de soltar se marca en azul mientras se arrastra.
- **Partida excluida**: casilla «Excluida» en la pestaña Partida. Conserva su
  medición y su descompuesto, pero no suma en el capítulo, ni en coste ni en
  venta, y no cuenta como «sin precio». En el árbol sale tachada. En el PDF y
  el Excel aparece «EXCLUIDO» en lugar del importe. En el BC3 viaja con
  factor 0 en el capítulo, así Presto la ve sin importe, y al volver a
  importarla queda marcada como excluida.

### Corregido
- Asistente IA (MCP): un número en texto con un solo punto («7.518») se lee
  como decimal (7,518) y no como 7.518 con separador de miles. Esto inflaba
  algunos precios propuestos.

## [0.1.0-alpha.45] - 2026-11-09

### Añadido
- **Tarifas de una base en la biblioteca** (Biblioteca → «Tarifas de una base
  (.sqlite)…»): carga de golpe todas las tarifas que lleva una base de precios
  del programa (S&P, Koolair, GEMIDI, Saltoki, Basor…): referencias,
  descripción, PVP y familia de cada material, y sus descuentos por familia,
  también encadenados. Así aparecen en la biblioteca (cuadros, cables,
  bandejas…), la IA las usa y la obra se puede pasar a la tarifa nueva.

### Corregido
- Emparejar: los modelos se comparan por serie y tamaño
  («CVHT-H-15/15-1,1kW-700RPM-F400» = «CVHT-15/15-1,1»), la potencia escrita
  dentro del modelo cuenta aparte, un sufijo tras guion no impide la
  coincidencia («20-45-H-O» = «20-45-H») y «2 zonas», «4 extractores» cuentan
  como dato. En un ciego real de garaje pasa de 2 a 10 partidas seguras de 19.

## [0.1.0-alpha.44] - 2026-11-09

### Corregido
- **Ciegos que no traen la cabecera de Presto** (p. ej. exportados con «EDT» y
  las columnas corridas: *EDT · Código · Resumen · CanPres…* encima de filas
  *Código · Nat · Ud · Resumen · CanPres · Pres · ImpPres*): las columnas se
  deducen del contenido a partir de la columna con «Capítulo»/«Partida», se
  lee el texto descriptivo de cada partida y se devuelve valorado en sus
  columnas Pres e ImpPres.
- «Nuevo…» con un ciego o un BC3 que no se puede leer (o si se cancela la
  elección del fichero) ya no deja abierta la obra anterior con la ficha de
  la especialidad: vuelve a la ventana con la especialidad elegida.

## [0.1.0-alpha.43] - 2026-11-08

### Añadido
- **Bases de precios en `.sqlite`**: «Bases de precios» abre también la base
  de datos del programa, no solo BC3. Lo que se copia o empareja desde ella
  entra con PVP, familia, descuento (también encadenado) y referencia de cada
  material, de modo que una oferta de hace meses se pasa a la tarifa nueva del
  fabricante con «Pasar la obra a esta tarifa». Lo copiado de un BC3 sigue
  entrando a neto.

## [0.1.0-alpha.42] - 2026-11-08

### Añadido
- **Clientes** (Obra → Clientes…): nombre o razón social, CIF, dirección,
  contacto, teléfono, correo, forma de pago y condiciones habituales. Se
  escriben una vez y en el PDF de la oferta se eligen con «📇 Elegir»;
  «Poner sus condiciones» añade su forma de pago y observaciones, y un
  cliente escrito a mano se guarda con «Guardar como cliente». Se guardan en
  `clientes.json` de la carpeta de configuración del usuario, nunca en el
  repositorio.
- **Ctrl+B**: abre Bases de precios buscando la partida seleccionada (su
  primera palabra y sus medidas, solo partidas). También en Precios → Bases
  de precios.
- **«🔍 Buscar en la base»** en la pestaña Partida, si la partida no tiene
  precio: abre «Emparejar» solo con ella (verde/naranja/rojo, «+ otra
  partida», asignar), con la base abierta o, si no hay, la de la
  especialidad de la obra.
- **Partidas compuestas al emparejar**: si la partida de la obra junta varias
  cosas («ventilador 1,1 kW + variador + 2 compuertas»), «+ otra partida»
  busca en la base y añade las que la completan, cada una con su cantidad.
  Al asignar, la partida queda descompuesta en esas partidas de la base (como
  auxiliares, con todo lo que cuelga de ellas y sus descuentos). La
  composición se recuerda en la biblioteca: el siguiente ciego con el mismo
  texto sale ya compuesto (★).
- **Emparejar la obra con una base** (Bases de precios → «Emparejar la obra
  con esta base…»): para cada partida sin precio (p. ej. de un presupuesto
  ciego) propone las 5 partidas de la base que mejor encajan, por modelo
  («CHGT/4-560-6»), medidas («400x300», o la inmediata superior), diámetro
  («Ø125», «D=125 mm»), potencia («1,1 kW»), palabras y unidad, en verde
  (segura), naranja (dudosa o empate) o rojo (sin candidato). Se asigna de una
  en una o todas las verdes: la partida conserva su código, texto y medición
  y recibe el descompuesto de la base, con los descuentos de fabricante que
  usa. Las parejas confirmadas se recuerdan en la biblioteca y la próxima vez
  salen marcadas con ★.
- **Pasar la obra a la tarifa nueva de un fabricante** (Biblioteca →
  «Pasar la obra a esta tarifa»): cada recurso guarda la **referencia del
  artículo** en la tarifa (columna «ref.» en Recursos; si no la tiene se usa
  la del origen del precio). Al cargar la tarifa del año, el PVP de cada
  recurso se busca por su referencia y el neto se recalcula con el
  descuento de su familia, simple o encadenado, que no cambia. Se informa
  de la subida media, de las referencias que ya no están en la tarifa (se
  quedan con el PVP anterior) y de los recursos sin referencia. Se deshace
  como cualquier otro cambio. Si la tarifa del año aún no ha llegado, usa la
  subida estimada del fabricante.
- La referencia se guarda en la base de datos de la obra (migración 0012) y
  en la biblioteca al guardar la obra.
- **«Nuevo…» pregunta qué vas a presupuestar**: ventilación de garaje y zonas
  comunes, PCI, climatización, ventilación de viviendas, fontanería o
  electricidad, y de dónde partes (ciego del cliente en Excel, BC3 o desde
  cero con la plantilla de la especialidad). «Presupuesto en blanco» sigue
  como antes. La especialidad se guarda con la obra.
- **Bases de precios por especialidad**: cada base se marca como general o de
  una especialidad; en una obra de esa especialidad solo se ofrecen sus bases
  y las generales (se puede ver todas) y se abre la suya de entrada.
- **Datos del edificio** (Obra → Datos del edificio…, y paso 3 de «Nuevo…»):
  bloques, viviendas, plantas, plazas y superficie de garaje, sectores,
  rampas, escaleras, vestíbulos, trasteros, cuartos… con los campos que pide
  cada especialidad. Se guardan con la obra; son la base de las reglas de
  medición.

### Añadido
- **Descuentos encadenados** de fabricante, hasta tres escalones («40+8»,
  «50+10+5»), en la tabla de descuentos de la obra (Recursos), al añadir un
  descuento, en la biblioteca y en `fijar_descuento_biblioteca` del MCP. El
  neto se calcula con el descuento único equivalente (40+8 → 44,8 %), que se
  muestra al lado; la cadena se guarda en la obra, en la base de datos y en
  la biblioteca, y viaja en el BC3 con los descuentos a la vista («Descuento
  FABA 40+8 %»), de donde se recupera al importarlo.

## [0.1.0-alpha.41] - 2026-11-02

### Añadido
- **Cambiar el tipo de un recurso** desde el descompuesto (desplegable en la
  columna Tipo: mano de obra, material, maquinaria, subcontrata, otros).
  Cambia en todas las partidas donde está el recurso y se avisa de cuántas.
- **Copiar una línea del descompuesto a otra partida**: botón 📋 en la línea
  y «Pegar …» junto a «+ Añadir línea…» en la partida de destino, con la
  misma cantidad.

## [0.1.0-alpha.40] - 2026-11-02

### Mejorado
- **Columnas que se ajustan a la ventana** en la ficha de la partida: el
  resumen, la columna Resumen del descompuesto y el comentario de la medición
  ocupan el ancho libre; los textos largos se recortan con «…» y se ven
  enteros al pasar el ratón.

### Seguridad
- `zip` 9.2 (RUSTSEC-2026-0429), con `calamine` 0.38 y `rust_xlsxwriter` 0.102.

## [0.1.0-alpha.39] - 2026-11-01

### Mejorado
- **Revit (.rvt): diámetro de los accesorios.** Codos, tes, reducciones,
  tapones e injertos salen por diámetro («Ø32», «Ø40x32»), según los tubos
  que tocan. Comparado con la medición real de una obra (hecha a mano sobre
  el mismo modelo): tubería al 0,04 % y codos, tes y tapones por diámetro
  iguales salvo uno.

## [0.1.0-alpha.38] - 2026-11-01

### Añadido
- **Descuento comercial** (pestaña Resumen): en % o «cerrar en» una cifra
  (calcula el descuento). Los precios de las partidas no cambian: sale como
  una línea («Suma», «Descuento comercial», «Presupuesto base») en la oferta
  PDF, el Excel y el resumen, y se aplica en el mismo % a cada certificación.
  El coste real compara con la venta y lo certificado netos de descuento.
- **Obra → Contratar…**: bloquea la venta de todas las partidas al precio
  vendido (si cambian costes o tarifas, cambia el margen, no lo que se
  cobra), guarda una revisión y la bloquea 🔒 como referencia del contrato.
  «Anular el contrato» lo deshace.
- **Coste real** (Obra → Coste real): se apuntan los gastos (facturas de
  material y subcontratas, horas de mano de obra con su €/h, otros) con
  proveedor, documento, capítulo y, si se quiere, el pedido. Por capítulo y
  por tipo, previsto frente a real, % gastado frente a % certificado (en rojo
  si se gasta por delante de lo certificado) y margen real a fecha
  (certificado − gastado). En Excel con la lista de gastos.
- **Pedidos registrados** (Obra → Pedidos): desde Informes → Pedido a
  fabricante o subcontrata, «Registrar en la obra» lo guarda con número,
  fecha, referencia, entrega y estado (borrador, enviado, anulado). En
  borrador se ajustan las cantidades; enviado, se anota lo recibido de cada
  línea («Recibido todo»). PDF y Excel del pedido registrado. Un pedido nuevo
  al mismo proveedor propone solo lo que falta por pedir.
- **Control de compras** (Obra → Control de compras): por recurso,
  presupuestado, necesario para lo certificado, pedido, recibido, por pedir y
  por recibir; en rojo lo pedido por encima del presupuesto.
- **Aviso de obra abierta en otro sitio**: al abrir una obra que otra persona
  (u otra ventana) tiene abierta, el programa dice quién, en qué equipo y
  desde cuándo, y pregunta antes de abrirla. Se usa un pequeño fichero
  `<obra>.abierta` junto a la obra, que se renueva cada minuto y se quita al
  cerrarla; uno de un programa cerrado de golpe se ignora a los 5 minutos.

### Cambiado
- La pantalla principal se ha dividido en módulos (árbol, ficha de partida,
  pestañas, menús, archivo, acciones) y sus pruebas van aparte. Nueva prueba
  que pinta la ventana entera en todas las vistas con presupuestos grandes.

## [0.1.0-alpha.37] - 2026-11-01

### Añadido
- **Actualización con un clic**: al arrancar, el programa mira si hay versión
  nueva en GitHub (sin enviar ningún dato) y muestra «⏶ Versión … disponible»
  en la barra de arriba. «Actualizar ahora» guarda la obra si hace falta,
  descarga el instalador, cierra el programa, lo instala y lo vuelve a abrir.
  También en **Ayuda → Buscar actualizaciones…**. Con la variable de entorno
  `PPTO_SIN_ACTUALIZAR` no se consulta nada.
- **Archivo → Importar → Modelo BIM (IFC o Revit)…**: mediciones de las
  instalaciones de un modelo, de cualquier especialidad (tuberías y sus
  accesorios, conductos, bandejas, cables, difusión de aire, valvulería,
  equipos, sanitarios, PCI, control, electricidad, iluminación). Un capítulo
  por clase (o por sistema y clase), una partida por tipo y medida (Ø o
  sección), en metros o unidades, con una línea de medición por planta y
  sistema. Sale sin precios, para valorar como un ciego. **Crear obra** o
  **Añadir a esta obra** (se puede deshacer).
  - **IFC** (2x3, 4 y 4.3): tipos, plantas (también de elementos dentro de
    espacios), sistemas, cantidades base y propiedades de longitud y tamaño,
    también las que Revit exporta en español; unidades en mm, cm o m.
  - **Revit `.rvt` sin Revit**, con rvt-rs (Apache-2.0): clase, familia y
    tipo; longitud y diámetro sacados de la geometría (sin sistemas). Fiable
    en Revit 2023–2025.
- `ppto modelo <obra.ifc|obra.rvt> [--bc3 salida.bc3] [--por-sistema] [--por-planta]`.

## [0.1.0-alpha.36] - 2026-10-31

### Añadido
- **Menú Obra → Contradictorios**: unidades o precios no previstos como
  capítulos `CTR-01`, `CTR-02`… (o marcando un capítulo existente), con
  fecha, motivo y estado (pendiente, aprobado, rechazado). Resumen del
  contrato: contratado + aprobados = vigente, y pendientes aparte. PDF de
  cada contradictorio con recuadro «Conforme» para la firma del cliente.
- **Menú Obra → Certificaciones**: lo ejecutado cada mes por partida,
  tecleando lo del mes o a origen (botón «100 %»), con anterior, mes y
  origen, % ejecutado y aviso en rojo si se supera lo presupuestado. A
  precios de venta (instaladora) o de ejecución con GG y BI en el resumen.
  Al **cerrar**, los precios quedan congelados; solo se reabre la última.
  Relación valorada en **PDF** (con IVA, retención, «a cobrar» y firmas) y
  en **Excel**.
- **Retención de garantía** (pestaña Resumen), guardada con la obra.
- Contradictorios y certificaciones se guardan en el fichero de la obra y
  en cada revisión (migración 0010).

## [0.1.0-alpha.35] - 2026-10-29

### Añadido
- **Árbol con lo que falta por valorar**: en **rojo** las partidas sin
  precio y en **naranja** las de descompuesto a medias (mano de obra sin
  material o material sin mano de obra; las subcontratadas no se marcan).
  Cada capítulo toma el color de lo peor que contiene, para encontrarlo
  aunque esté plegado. Encima del árbol, el recuento («■ 12 sin valorar ·
  ■ 5 incompletas»); al pasar el ratón, el motivo. También en la búsqueda.
- **F5 abre renglón**, como en Presto 8.8: con el ratón sobre una partida
  del árbol, partida nueva **encima** de ella (sobre un capítulo, al final
  de él); con el ratón sobre una fila del descompuesto, línea nueva encima
  de esa fila. También con clic derecho → «Insertar partida aquí» y con el
  botón «+» de cada fila del descompuesto. Un solo «Deshacer» lo quita.

- **Guardado automático**: cada minuto, si hay cambios sin guardar, se
  escribe una copia de recuperación (no crea revisiones), y también al cerrar
  la ventana. Si el programa se cierra de golpe, al abrirlo de nuevo pregunta
  si quiere **recuperar** el trabajo. Al guardar, la copia se borra.

### Corregido (revisión de integridad de datos)
- **Partidas de precio directo** (sin descomponer) faltaban en Recursos, en
  la explosión, en los pedidos y en el coste de obra. Ahora salen en su
  propio grupo («Partidas de precio directo») y en la columna «Sin
  descomponer» del coste de obra.
- Con **factores** en el descompuesto (p. ej. 0,1 × 2,002), las cantidades
  de recursos usaban la cantidad redondeada y el precio la exacta (como
  Presto): la explosión, los pedidos y las horas podían desviarse. Ahora
  usan la exacta.
- **GG, BI e IVA** se guardan con la obra: al volver a abrirla ya no vuelven
  a 13/6/21. También se recuerda el **Excel del ciego**, para «Devolver
  valorado» sin tener que buscarlo.
- El **BC3** avisa si la obra usa opciones de costes indirectos o de
  redondeo distintas de las de Presto (no caben en el formato), con el PEM
  que saldrá en Presto.
- Los saltos de línea de los textos de un BC3 se leen como en el resto del
  programa.

### Pruebas
- Generador de **presupuestos aleatorios repetibles** y pruebas de ida y
  vuelta con cientos de ellos: fichero de la obra (y revisiones), BC3, copiar
  y pegar entre obras y JSON; explosión, pedidos, mano de obra y coste
  cuadran con el PEM.
- Pruebas de punta a punta de la herramienta `ppto` y medición de la
  **cobertura** en cada PR.

## [0.1.0-alpha.34] - 2026-10-29

### Añadido
- Menú **Informes** con un desplegable de cuatro informes:
  - **Pedido a fabricante**: el material de cada fabricante (por su tarifa
    o por la oferta de su precio) con cantidad total, PVP, descuento, neto,
    oferta y partidas que lo usan. En **PDF** listo para enviar (con los
    datos de la empresa del perfil de PDF y los del fabricante de la
    Biblioteca) o en **Excel**; también todos en un Excel, una hoja por
    fabricante. Lo que no tiene proveedor sale aparte, en naranja.
  - **Pedido a subcontrata**: lo mismo para las subcontratas.
  - **Mano de obra prevista**: horas y jornadas por oficio, en toda la obra
    y por capítulo.
  - **Coste de la obra**: material, mano de obra, maquinaria, subcontratas
    y otros por capítulo, frente a la venta, con beneficio y margen.

### Corregido
- **Importar ciego** acepta el Excel de **solo mediciones** de Presto
  (Código, Nat, Ud, Resumen, Comentario, Cantidad, CanPres), sin columna de
  precio: lee las líneas de medición, separa el resumen del texto cuando
  vienen en la misma celda y, al devolverlo valorado, añade las columnas
  PrPres e ImpPres (con fórmula) detrás de las del cliente.

## [0.1.0-alpha.33] - 2026-10-28

### Corregido
- En Windows, guardar la bandeja de propuestas o la biblioteca podía fallar
  con «Acceso denegado» si otro proceso (el programa y la IA a la vez,
  OneDrive o el antivirus) tenía el fichero abierto un instante: ahora se
  reintenta.

## [0.1.0-alpha.32] - 2026-10-28

### Añadido
- **Origen del precio**: cada recurso puede vincularse a la oferta que
  justifica su precio (fabricante o proveedor, nº, fecha, validez, artículo,
  neto ofertado y **documento**). En **Recursos**, columna «Origen del
  precio»: 🖹 abre el documento, el texto sale en naranja si la oferta ha
  vencido y «≠» avisa si el precio ya no es el ofertado.
- El documento se guarda con la **ruta que se elija en cada caso** (carpeta
  de la obra, unidad de red, OneDrive…), sin copiarlo. Si se mueve, el botón
  pasa a «🖹 ?» y permite volver a vincularlo.
- **Biblioteca → Ofertas y datos de fabricantes**: lista de ofertas con su
  documento, alta de ofertas y datos del fabricante (razón social, CIF,
  contacto, teléfono, email, condiciones). Al vincular un recurso se puede
  elegir la oferta y el artículo de la biblioteca y aplicar su neto.
- La IA guarda la ruta del documento al registrar una oferta (`documento`).

### Corregido
- Se quita el símbolo ⚠, que la fuente no tiene y salía como un cuadro.

## [0.1.0-alpha.31] - 2026-10-28

### Añadido
- **Copiar y pegar entre obras**, como en Presto: con dos ventanas abiertas
  (**Archivo → Abrir en otra ventana…** o **Nueva ventana**), **Ctrl+C** copia
  la partida elegida (o clic derecho → Copiar, también capítulos enteros) y
  **Ctrl+V** la pega en el capítulo elegido de la otra obra, con su
  descompuesto, recursos, medición y descuento de fabricante. Se puede deshacer.
  - Lo que ya existe igual se reutiliza; una partida o capítulo con el mismo
    código y distinto contenido entra como `CÓDIGO_1`; un recurso con el mismo
    código y otro precio usa el de la obra de destino (y se avisa).

## [0.1.0-alpha.30] - 2026-10-27

### Añadido
- **Archivo → Comparar con…** otra revisión (R1, R2…) o un fichero BC3 (p. ej.
  la versión del cliente): partidas nuevas, quitadas y cambiadas, cantidades y
  precios antes y ahora, diferencia de cada partida y del PEM (en € y %).
- **Archivo → Nuevo desde plantilla**: Climatización (RITE), Ventilación de
  garaje (CTE, UNE 100166) y Protección contra incendios (RIPCI). Cada una con
  capítulo 00 de observaciones (criterio de valoración, exclusiones,
  condiciones), capítulos y partidas habituales con texto descriptivo (sin
  precio), legalización y capítulo 99 de contradictorios.

## [0.1.0-alpha.29] - 2026-10-27

### Añadido
- Vista **Mediciones** (Ctrl+4): todas las hojas de medición seguidas, con el
  total de cada partida y búsqueda. Comentario, Uds, Largo, Ancho y Alto se
  editan en la tabla; las fórmulas y subtotales, en la ficha.
- Vista **Recursos**: **horas por oficio** (horas, jornadas de 8 h e importe)
  y **compras por fabricante** (referencias, importe a PVP, neto y descuento
  medio).

### Cambiado
- Atajos de vistas: Ctrl+1 ficha, Ctrl+2 presupuesto, Ctrl+3 precios,
  Ctrl+4 mediciones, Ctrl+5 recursos, Ctrl+6 subcontratar, Ctrl+7 resumen.

## [0.1.0-alpha.28] - 2026-10-27

### Añadido
- **Vistas de la obra** (pestañas, menú **Ver** y atajos **Ctrl+1 … Ctrl+6**):
  - **Presupuesto**: todo el presupuesto en una tabla con capítulos plegables
    (Código · Ud · Resumen · Cantidad · Precio · Importe) y el PEM al pie. La
    cantidad y el precio directo se editan en la celda; los precios a 0 en
    rojo; clic en el código abre la ficha de la partida.
  - **Precios y márgenes**: todas las partidas con coste, sobrecoste, venta,
    margen sobre venta e importe; ordenable por columnas, búsqueda y filtros
    «solo sin precio» y «margen por debajo de x %». El sobrecoste de cada
    partida se cambia en la propia tabla, con los totales y el margen global
    arriba.

## [0.1.0-alpha.27] - 2026-10-26

### Añadido
- **Archivo → 📄 PDF / Imprimir…** a primer nivel, con el atajo **Ctrl+P**.

### Corregido
- El resumen y la unidad de un recurso (mano de obra, material…) se pueden
  escribir y cambiar después de crearlo, en la tabla del descompuesto y en la
  pestaña Recursos. Antes, un recurso creado sin texto se quedaba sin él.

## [0.1.0-alpha.26] - 2026-10-26

### Cambiado
- Barra superior agrupada en menús: **Archivo** (nuevo, abrir, guardar,
  importar, exportar, ejemplo, salir), **Edición** (deshacer, rehacer,
  cortar/copiar/pegar la partida elegida, buscar), **Precios** (tarifas,
  biblioteca, bases de precios, legalización), **IA** (asistente, propuestas),
  **Ver** (claro/oscuro, informe de importación) y **Ayuda** (versión,
  novedades). A la vista quedan deshacer/rehacer, guardar, asistente,
  propuestas, revisión y PEM.

### Añadido
- Atajos: Ctrl+N nuevo, Ctrl+O abrir, Ctrl+S guardar, Ctrl+Mayús+S guardar
  como, Ctrl+F buscar partida (además de Ctrl+Z / Ctrl+Y).

## [0.1.0-alpha.25] - 2026-10-26

### Añadido
- Asistente: **varias conexiones de IA guardadas** (p. ej. «Claude», «ChatGPT
  trabajo», «Ollama local»), cada una con su servicio, clave, modelo y precios.
  Se elige con el desplegable **IA:** del panel en modo directo; en Ajustes se
  guardan con «Guardar como conexión» y se borran con «Borrar». Los ajustes de
  versiones anteriores pasan a ser la primera conexión.

## [0.1.0-alpha.24] - 2026-10-26

### Añadido
- Asistente en modo directo: además de Claude (Anthropic), **ChatGPT (OpenAI)**
  y cualquier servicio **compatible con OpenAI** (Gemini, Mistral, Ollama o
  LM Studio en el propio equipo). Mismas herramientas y mismas reglas: la IA
  solo hace propuestas. Al pegar la clave se elige el servicio solo
  (`sk-ant-…` Claude, `sk-…` ChatGPT) y avisa si no cuadra.
- Árbol: clic derecho en el nombre de la obra o en el espacio libre →
  «Nuevo capítulo» (y «Pegar aquí» en el nivel principal). Soltar un
  subcapítulo en el espacio libre lo lleva al nivel principal.

### Cambiado
- Se quita el botón «+ Capítulo»: todo se hace con el clic derecho.
- Mensaje claro cuando la clave de la API es de otro servicio (antes solo
  «invalid x-api-key»).

## [0.1.0-alpha.23] - 2026-10-26

### Corregido
- Importar BC3: los códigos que solo se diferencian por espacios al principio
  (« TLIT15.20» y «TLIT15.20», que Presto trata como conceptos distintos) ya no
  se mezclan. El que lleva espacios pasa a llamarse «TLIT15.20_1» y se avisa en
  el informe de importación. Antes aparecían referencias circulares falsas y
  se perdía uno de los dos conceptos.

## [0.1.0-alpha.22] - 2026-10-25

### Añadido
- **Bases de precios** (botón «Bases de precios…»): se añaden BC3 de bases de
  precios (propias, de fabricante o distribuidor; se guarda una copia en la
  carpeta de datos del usuario), se busca por código o texto y se filtra por
  tipo (mano de obra, material, maquinaria, subcontrata, partidas).
  - **Copiar a la obra**: los conceptos marcados (las partidas con su
    descompuesto) quedan en la obra sin colocar en el árbol, disponibles en
    «+ Añadir línea…». Lo que ya existe en la obra no se toca.
  - **Copiar y añadir a la partida**: con una partida elegida en el árbol,
    los recursos marcados entran como líneas suyas con cantidad 1.
  - Se puede deshacer.

## [0.1.0-alpha.21] - 2026-10-25

### Añadido
- Botón **Info** en la barra de herramientas (junto a Deshacer/Rehacer): versión
  instalada, carpeta del programa y de los datos, y enlace a las novedades.
  La versión también aparece en el título de la ventana.
- Prueba del campo «Título» del menú del capítulo pinchando en él como lo
  haría el ratón (pulsar y soltar en fotogramas distintos).

## [0.1.0-alpha.20] - 2026-10-25

### Corregido
- Árbol: al pinchar en el campo «Título» del clic derecho de un capítulo, el
  menú se cerraba. Ahora se queda abierto para escribir; se cierra al pulsar
  una opción, Enter, «Guardar» o fuera del menú.

## [0.1.0-alpha.19] - 2026-10-25

### Añadido
- Árbol: el clic derecho en un capítulo o subcapítulo permite cambiar su
  título (escribir y Enter o «Guardar»). Antes, un subcapítulo creado sin
  título no se podía titular después.

## [0.1.0-alpha.18] - 2026-10-25

### Corregido
- Árbol: en la alpha.17 el clic en el título de un capítulo ya no lo abría ni
  lo cerraba (la zona para arrastrarlo se quedaba el clic). Ahora el título
  abre y cierra con un clic y se arrastra manteniendo pulsado.

## [0.1.0-alpha.17] - 2026-10-25

### Añadido
- Árbol: **Cortar**, **Copiar** y **Pegar aquí** en el menú del clic derecho
  para mover o copiar partidas a otro capítulo o subcapítulo. Copiar pone la
  misma partida (mismo código y precio, como Presto) con su cantidad y su
  medición; la cantidad de cada capítulo es independiente.
- Se puede soltar una partida arrastrada dentro de un subcapítulo vacío, no
  solo sobre su título.
- Los capítulos y subcapítulos también se arrastran: se coge el título y se
  suelta sobre el título de otro capítulo para meterlo dentro.

### Corregido
- Instalador: corregido un error de sintaxis de la alpha.16 que impedía
  ejecutar `instalar.ps1` («La referencia de variable no es válida»).

## [0.1.0-alpha.16] - 2026-10-21

### Corregido
- BC3 con descuentos a la vista: la línea «Descuento FABRICANTE −x %» se
  exporta con la naturaleza del recurso descontado (material, mano de obra o
  maquinaria). Antes salía como «Otros» y en Presto restaba en OtrPres en
  lugar de en MatPres.
- Instalador: espera a que el programa se cierre del todo y reintenta la
  copia durante unos segundos. Antes podía fallar con «el archivo está siendo
  utilizado por otro proceso» aunque el programa ya se hubiera cerrado.

## [0.1.0-alpha.15] - 2026-10-20

### Corregido
- Presupuesto en PDF: los datos de la obra (título, dirección, cliente y
  referencia) se guardan por obra y se recuperan al volver a abrir la
  ventana o el programa. Antes se vaciaban cada vez.

## [0.1.0-alpha.14] - 2026-10-20

### Corregido
- Ciego en Excel: se aceptan las exportaciones de Presto sin mediciones,
  con cabecera «Pres» (en lugar de «PrPres») y filas «Total CÓDIGO» en la
  columna Resumen (en lugar de Parcial). Antes no se encontraba la cabecera
  o los capítulos quedaban anidados mal.

## [0.1.0-alpha.13] - 2026-10-20

### Cambiado
- BC3: las subcontratas se exportan como **material (tipo 3)** en lugar de
  tipo 0. Presto 8.8 tomaba el tipo 0 sin descompuesto por una unidad de
  obra; como material suma en el material y basta marcarla «Subcontratado».

## [0.1.0-alpha.12] - 2026-10-20

### Corregido
- BC3 con descuentos a la vista: cuadra **al céntimo** con la obra. Aplicar
  el descuento al importe de la línea (como hace Presto) en vez de al precio
  unitario movía algún céntimo por partida (6,73 € en una obra real); ahora
  se añade una línea «Ajuste de redondeo de descuentos» (AJ.REDONDEO,
  0,01 € × céntimos) en las partidas que lo necesitan. Al reimportar el BC3
  el ajuste se quita junto con las líneas de descuento.

## [0.1.0-alpha.11] - 2026-10-19

### Añadido
- Al importar un BC3 exportado con los descuentos a la vista (recurso a PVP
  + línea «Descuento FABRICANTE x %»), se recuperan la tarifa del recurso y
  el descuento del fabricante, y se quitan esas líneas: la obra vuelve a
  tener sus «Descuentos por fabricante» editables. El importe no cambia.

## [0.1.0-alpha.10] - 2026-10-19

### Quitado
- «Precio de venta a partir del PEM» en «Resumen y venta»: era una
  calculadora que no cambiaba ningún precio. El margen se ve y se fija
  partida a partida (sobrecoste, margen sobre venta, venta bloqueada).

### Cambiado
- Legalización (rol instalador): la tarifa de comparación usa el sobrecoste
  de la obra (GG + BI) en lugar de la calculadora quitada.

## [0.1.0-alpha.9] - 2026-10-19

### Añadido
- **Venta bloqueada por partida**: «Venta bloqueada €/ud» o el botón
  «🔒 Bloquear en …»; la partida se vende a ese importe aunque cambie su
  coste (sobrecoste y margen se recalculan; en rojo si se pierde dinero).
  Se ve con 🔒 en la tabla y sale en el PDF.
- **Sobrecoste y margen sobre venta** en cada partida y en la tabla de
  «Resumen y venta» (y el total de la obra).
- **Sobrecoste propio por partida.** En la pestaña Partida, «Sobrecoste de esta
  partida %» sale relleno con el margen de la obra (GG + BI); si se escribe
  otro, esa partida tiene el suyo (venta = precio × (1 + margen)) y un botón
  la devuelve al de la obra. Se ve en el desglose, en
  la columna «Margen %» de la tabla de «Resumen y venta» (en negrita los
  propios) y en el PDF de instaladora. Se guarda con la obra y se puede
  deshacer.

## [0.1.0-alpha.8] - 2026-10-19

### Añadido
- **Coste y venta partida a partida.** En la pestaña Partida, debajo del
  precio, el desglose completo por unidad y por importe: mano de obra,
  material, subcontrata, maquinaria y otros → coste directo → costes
  indirectos → PEM → gastos generales → beneficio industrial → **venta sin
  IVA**, con el margen de la partida. En «Resumen y venta», tabla de todas las
  partidas con coste y venta (unitarios e importes); al pulsar un código se
  abre su desglose.
- **PDF de instaladora con precios de venta**: casilla «Precios de venta en
  cada partida» (marcada por defecto en el perfil Instaladora). Cada partida
  sale a PEM + GG + BI con los porcentajes de «Resumen y venta», igual que su
  desglose en pantalla, y capítulos y total suman esos importes. Antes el PDF
  de instaladora imprimía el precio de ejecución material (el coste si no hay
  costes indirectos).
- Exportar BC3 para **Presto antiguo** (menú «📤 Exportar BC3» → «Presto
  antiguo (códigos de 12 caracteres)»; MCP `exportar_bc3` con
  `longitud_codigo`). Las versiones antiguas cortan los códigos al importar y
  juntaban conceptos distintos (p. ej. un tubo y su línea de descuento, o dos
  rejillas de la misma serie), cambiando el precio de la obra. Ahora los
  códigos largos se renombran a códigos únicos y cada línea de descuento
  sigue a su recurso; el importe no cambia.

## [0.1.0-alpha.7] - 2026-10-19

### Corregido
- MCP `proponer`: `nueva` se acepta también como texto JSON (clientes con el
  esquema de herramientas anterior lo envían así).

## [0.1.0-alpha.6] - 2026-10-19

### Añadido
- Contradictorios y adicionales: una propuesta puede traer `nueva` (capítulo,
  unidad, resumen, texto y cantidad) para una partida que no está en el
  presupuesto; al aceptarla se crea la partida y, si falta, su capítulo detrás
  del indicado. MCP `proponer` y `proponer_lote` aceptan `nueva`; la tarjeta
  de la propuesta la marca como «NUEVA en …».

## [0.1.0-alpha.5] - 2026-10-19

### Añadido
- Descuentos a la vista: al exportar a BC3, cada material de tarifa sale a
  su PVP con una línea porcentual negativa «Descuento FABRICANTE x %» detrás
  (máscara = código del recurso), para que Presto muestre PVP y descuento.
  El importe puede variar algún céntimo por el redondeo de la línea. En la
  ventana, bajo el resumen del material se ve «PVP … − x % FABRICANTE».

## [0.1.0-alpha.4] - 2026-10-18

### Añadido — biblioteca de precios (paso 1)
- Crate `ppto-biblioteca`: partidas con descompuesto y versiones; por
  fabricante, descuentos (general y por grupo), tarifas por año con
  comparación y aviso de tarifa antigua, subida estimada y ofertas en netos
  con descuento real. Fichero propio, opcionalmente compartido.
- MCP: `buscar_biblioteca`, `estado_biblioteca`, `guardar_en_biblioteca`,
  `registrar_tarifa`, `registrar_oferta`, `fijar_descuento_biblioteca`. La
  IA consulta la biblioteca antes de estimar.
- Interfaz: ventana «Biblioteca…» (guardar la obra, fabricantes, cargar
  tarifa de un año, descuentos y búsqueda de partidas).

### Añadido — legalización
- Crate `ppto-legalizacion` y ventana «Legalización…» (RITE o PCI, memoria o
  proyecto, terciario o viviendas): una partida por disciplina en el
  capítulo `LEG` con todo el descompuesto. La tarifa sale de nuestros
  costes: horas por tarea (memoria, tramitación y dirección, redacción,
  justificaciones RITE y RSIF, visitas a obra y de la OCA) por el coste de
  cada perfil, desplazamientos (horas, km, aparcamiento, dietas) y margen
  según el tamaño del encargo; tasas, EICI y visados se repercuten sin
  margen. Los honorarios en % del PEM quedan como referencia de mercado.
- RITE art. 15: documento exigido según la suma de potencias de calor o de
  frío (proyecto por encima de 70 kW).
- Avisos de proyecto o memoria en PCI (DB SI 4) y frigoríficas (RSIF nivel 2).
- «Rellenar desde el presupuesto»: propone potencias, circuitos RSIF,
  refrigerante, instalación frigorífica, sistemas PCI, BIE y detección a
  partir de las mediciones, con la partida de la que sale cada dato.
- Baremo por año en `legalizacion.json`, fuera del repositorio; costes,
  horas y margen se editan en la ventana.

## [0.1.0-alpha.3] - 2026-10-16

### Añadido
- MCP `proponer_lote`: hasta 40 propuestas por llamada, con los recursos
  comunes definidos una vez, líneas abreviadas y medios auxiliares
  automáticos. Valorar una obra entera pasa de una llamada por partida a
  unas pocas.

### Corregido
- BC3 ciegos de Presto: las unidades de obra sin tipo (0) y sin
  descompuesto que cuelgan de un capítulo se importan como partidas (antes
  como «otros», y la IA no podía proponer su precio). Las obras ya abiertas
  se corrigen al aceptar la propuesta.

## [0.1.0-alpha.2] - 2026-10-15

### Añadido — instalador para Windows
- Cada versión publica `presupuestos-bc3-<versión>-windows.zip` con
  `ppto-gui.exe`, `ppto-mcp.exe`, `ppto.exe` e `instalar.bat`: instala para
  el usuario sin administrador, crea accesos directos y configura Claude
  Desktop (con copia de seguridad) si está instalado.

### Añadido — panel del asistente
- **✨ Asistente**: conversación con la IA por obra, con adjuntos (ofertas,
  tarifas, mediciones) e informes. Modo *encargo por MCP* (gratis: «atiende
  el asistente» en Claude Desktop) o *directo* con clave de API, en segundo
  plano, con coste por respuesta y límite de gasto mensual.
- MCP: `leer_mensajes`, `responder`, `leer_adjunto` (Excel, PDF, CSV) y
  `guardar_informe`; `herramientas_api` y `ejecutar` para el modo directo.
- Nuevo crate `ppto-asistente` (bucle de herramientas con la API de
  mensajes, caché de instrucciones, reintentos, control de gasto).
- «Reaplicar aceptadas»: vuelve a aplicar las propuestas aceptadas al abrir
  de nuevo el Excel ciego.

### Corregido
- La bandeja de propuestas se podía perder cuando el programa y el MCP la
  escribían a la vez o fallaba una lectura: ahora se modifica con fichero de
  bloqueo y no se sobrescribe si no se puede leer.

### Cambiado
- MCP `proponer`: solo admite descompuestos (material, mano de obra,
  maquinaria o subcontrata y medios auxiliares); los precios directos se
  rechazan.

### Añadido — descuentos por fabricante
- Recursos con **PVP de tarifa y fabricante** (`PrecioTarifa`): el neto es
  PVP × (1 − descuento del fabricante). `Presupuesto::descuentos`,
  `fijar_descuento` (recalcula todos los recursos del fabricante),
  `fijar_tarifa`, `fabricantes`. Escribir el neto a mano desliga la tarifa.
- Base de datos: migración 0004 (PVP, fabricante y tabla de descuentos por
  revisión). El BC3 sigue llevando netos.
- Propuestas de la IA: líneas con `pvp` y `fabricante` y descuentos
  estimados por fabricante, que solo se usan si la obra no tiene uno.
- Interfaz: Recursos → «Descuentos por fabricante» (editar o añadir) y
  columna de tarifa con el PVP editable.
- **Descuentos por grupo de producto** (p. ej. S&P E08): clave «S&P/E08»;
  un recurso con grupo usa el descuento del grupo si existe y, si no, el
  general del fabricante. Grupo editable en Recursos; quitar un descuento
  de grupo devuelve sus recursos al general. Migración 0005.

### Añadido — propuestas de la IA con aprobación (P-021)
- `ppto_core::propuesta`: propuesta de descompuesto o precio directo para
  una partida, con confianza y justificación; `aplicar_propuesta` (reutiliza
  recursos existentes con su precio, da de alta los nuevos, todo o nada) y
  `simular_propuesta`.
- `ppto-propuestas`: obra activa publicada por el programa y bandeja de
  propuestas compartida con el MCP (escritura atómica).
- MCP: `abrir_obra_activa`, `partidas_sin_precio`, `buscar_tarifas`,
  `proponer` y `ver_propuestas`. Ninguna herramienta modifica el presupuesto.
- Interfaz: «✨ Propuestas IA (n)» con vista previa del precio e importe,
  descompuesto, justificación, Aceptar/Rechazar, aceptar en bloque las de
  confianza alta y Deshacer (la propuesta vuelve a pendiente).

### Añadido — coeficiente de dificultad
- `Presupuesto::aplicar_dificultad(ámbito, coeficiente)`: multiplica los
  rendimientos de mano de obra propia de toda la obra, un capítulo o una
  partida (y de sus auxiliares). No toca el precio de la hora, materiales,
  maquinaria ni subcontratas; los % se recalculan. Partidas o auxiliares
  compartidos con otros capítulos no se tocan y se informan. Informe de
  horas y coste antes/después.
- Interfaz: pestaña Recursos → «Coeficiente de dificultad», con vista previa,
  motivo y Deshacer. Se anota en la auditoría de la revisión al guardar
  (`Almacen::anotar`).

### Añadido — modo claro / oscuro
- Interfaz: botón «☀ Claro» / «🌙 Oscuro» en la barra; la elección se guarda
  en `tema.txt` de la carpeta de configuración (sin elección, sigue al
  sistema). Colores de tipo de recurso legibles en los dos modos.

### Añadido — tarifas de subcontratas
- `ppto-tarifas`: lee la tarifa de una subcontrata en Excel (Referencia,
  Descripción, Precio y, si la hay, Unidad; proveedor y año del título).
  Sin columna de unidad, la deduce de la descripción («/ METRO», «(1H)»,
  cable, tubo…) y marca las dudosas para revisar. Biblioteca de tarifas en
  `tarifas.json` de la carpeta de configuración (nunca en el repositorio),
  búsqueda en todas y alta como recurso de subcontrata `PROVEEDOR.REFERENCIA`.
- Interfaz: «Tarifas…» (importar, revisar unidades y precios, guardar) y
  «+ Añadir línea… → De tarifa de subcontrata».
- CLI: `ppto tarifa <tarifa.xlsx>` lista los recursos con su unidad.

### Añadido — subcontrata a ratio
- `ppto_core::ratio`: `Presupuesto::aplicar_ratio(PaqueteRatio)` aplica al
  presupuesto una subcontrata por unidad de contratación (p. ej. montaje VRF
  a € por máquina): medidor = suma de las cantidades de las partidas
  elegidas; en cada partida se quitan los recursos que pone la subcontrata
  y se añade la línea de subcontrata; reparto en proporción al coste propio
  retirado (Σ rendimientos × cantidades = medidor exacto); los medios
  auxiliares se conservan. Partida entera o solo mano de obra = paquete de
  una partida. Informe: importe, retirado, coste antes/después, horas.
- Interfaz: «Subcontrata a ratio» en la pestaña Subcontratar, con vista
  previa y Deshacer.

### Añadido — presupuestos ciegos
- `ppto-ciego`: importa el listado de Presto en Excel (.xlsx/.xls) y devuelve
  el mismo .xlsx con los precios (solo se escriben las celdas PrPres;
  `fullCalcOnLoad`). Mediciones a precisión completa para cuadrar al céntimo
  con el Excel; parciales fijos; números y códigos guardados como texto;
  partidas repetidas en varios capítulos. Validado con un ciego real de 507
  partidas y 1.684 líneas de medición (no se sube).
- `traer_precios` / `Presupuesto::traer_precio`: trae de otra obra o de un BC3
  el descompuesto completo (o el precio directo) de cada partida sin precio.
- Partidas sin descomponer con precio directo (como en Presto).
- `ppto_core::formato::cant`: cantidades sin ceros sobrantes.
- CLI `ppto ciego`; interfaz: menú «📋 Ciego» y precio directo en la partida.
- Interfaz: **Deshacer / Rehacer** (Ctrl+Z, Ctrl+Y) de todos los cambios del
  presupuesto, hasta 200 pasos; navegación anterior/siguiente/sin precio
  (Ctrl+↑/↓) y buscador de partidas.

### Añadido — PDF (P-016)
- `ppto-pdf`: presupuesto en PDF con Typst incluido (ADR-0007): portada con
  logo, fecha y revisión; capítulos y subcapítulos; textos justificados con
  partición silábica en castellano; mediciones; resumen con GG, BI, IVA, total
  en letra y firma; hoja de observaciones. Plantilla editable.
- `ppto_core::formato::en_letra` (importe en letra) y `fecha_larga`/`fecha_hoy`.
- Interfaz: botón «PDF…» con ventana de opciones que recuerda empresa, firma,
  logo y observaciones. CLI: `--pdf`.
- Perfiles de empresa en el PDF (`ppto_pdf::Perfiles`): instaladora (sin PEM,
  GG ni BI) e ingeniería (PEM + GG + BI) de serie, cada uno con su logo
  (copia guardada), empresa, firma y observaciones tipo; duplicar y borrar.

### Cambiado
- Versión mínima de Rust: 1.92 (requisito de Typst).

### Añadido — edición (P-014)
- `ppto-core::edicion`: `nuevo_capitulo`, `nueva_partida`, `nuevo_recurso`,
  `anadir_linea`, `quitar_linea`, `quitar_y_purgar`, `mover_linea`,
  `borrar_concepto`, `padres`, `fijar_unidad`, `codigo_libre`. Cada operación
  deja el presupuesto válido o no lo toca.
- Interfaz: botón «Nuevo», «+ Capítulo», menú contextual en el árbol, ventana
  «Añadir línea…» con buscador o recurso nuevo, ^ v x en el descompuesto y
  unidad editable.
- Subpartidas (auxiliares descompuestos) a cualquier nivel: crear desde
  «Añadir línea…», entrar pulsando su código, «<< Volver» y ruta superior;
  `Presupuesto::ruta`.
- Arrastrar y soltar partidas en el árbol entre capítulos y niveles
  (`Presupuesto::trasladar_linea`: conserva cantidad y hoja de medición;
  si no es válido, no cambia nada).

### Validado con Presto 8.8 (10-10-2026)
- **Importación de una obra real** (climatización, 208 conceptos, CI 45 %,
  descuentos y porcentajes): 52/52 partidas, 5 capítulos y PEM 157.310,88 €
  al céntimo. El fichero real no se incluye en el repositorio.
- **Exportación**: el BC3 del ejemplo abierto en Presto da 7.005,15 € y el
  mismo desglose por partidas y naturalezas.

### Corregido
- Redondeos como Presto 8.8: porcentaje = redondeo(base/100, dec. rendimiento)
  × puntos; factor × rendimiento sin redondear antes de multiplicar.
- `~C` de partidas = coste sin costes indirectos; capítulos y raíz, con ellos
  (lectura y escritura).
- BC3 que declara ANSI pero llega en UTF-8: se lee bien y se avisa; aviso si
  hay caracteres «�» (tildes perdidas antes de importar).
- Material (tipo 3) con descomposición: información, no aviso.
- CI: la comprobación DCO ignora los commits de fusión que crea GitHub.

### Añadido
- `ppto-mcp`: servidor MCP de lectura y simulación (P-020) — abrir BC3/SQLite,
  resumen, búsqueda, detalle de conceptos, recursos y horas, simulación de
  CI/precios/cantidades y de subcontratas, exportación a Excel y BC3.
  Guía en `docs/mcp.md`.
- Exportador BC3 (P-011) en el formato de Presto 8.8 (FIEBDC-3/2002, ANSI,
  CRLF) con pruebas de ida y vuelta; `--bc3 salida.bc3` en `demo` e
  `importar` y botón «Exportar BC3…».
- Texto descriptivo (`~T`) visible y editable; incluido en el Excel.
- `ppto-informes`: libro Excel con Resumen, Presupuesto (agrupado por
  capítulos), Descompuestos, Mediciones, Recursos y Horas por oficio,
  preparado para imprimir en A4. `ppto demo|importar … --excel f.xlsx` y
  botón «Excel…» en la interfaz. Cifras del motor, sin fórmulas de Excel.
- Opción «Redondear partidas que actúan como auxiliares» (Presto; desmarcada).
- Costes indirectos de obra aplicados por partida, con las opciones de
  redondeo de Presto; PEM con indirectos y coste directo por separado. Se
  leen del `~K` del BC3, se guardan en SQLite (migración 2) y se editan en
  «Resumen y venta». Recursos y subcontratas pasan a comparar con coste directo
  (`Explosion::coste_directo`, `ResultadoEscenario::coste_original/coste_escenario`).
- `ppto-bc3`: importador FIEBDC-3 (P-010) con lectura tolerante de `~V ~K ~C
  ~D ~Y ~T ~M ~N`, codificación ANSI/UTF-8, incidencias con número de línea,
  reconstrucción de la raíz, ruptura de ciclos y comparación de precios
  recalculados frente a los declarados en el BC3.
- `ppto importar <fichero.bc3> [--db …] [--todo]` y botón «Importar BC3…»
  con informe de importación en la interfaz.
- `Presupuesto::valorar`: valoración en bloque (4.000 partidas en ~70 ms).
- Líneas porcentuales con máscara FIEBDC-3 (prefijo del código antes de `%`/`&`);
  en BC3 el rendimiento del porcentaje se lee como fracción (0.03 = 3 %).
- `ppto-gui`: interfaz de escritorio básica (prototipo de P-013): árbol de
  capítulos, descompuesto y mediciones editables con recálculo inmediato,
  recursos con precios editables, comparación de ofertas de subcontrata,
  resumen PEM→PEC y precio de venta por margen; abrir y guardar revisiones
  en SQLite.
- `ppto-core`: `actualizar_medicion`, `fijar_rendimiento`, `fijar_precio` y
  módulo `formato` (lectura y escritura de números en notación española).
- `ppto-db`: `listar_revisiones` y `siguiente_etiqueta`.
- `scripts/windows/`: accesos directos para abrir la interfaz y ejecutar pruebas.

## [0.1.0-alpha.1] — 2026-10-09

### Añadido
- `ppto-core`: conceptos, precios descompuestos jerárquicos con detección de
  ciclos, líneas porcentuales, mediciones con fórmulas y subtotales,
  redondeo comercial por ámbitos, explosión de recursos con descuadre de
  redondeo, margen sobre venta y recargo sobre coste, resumen PEM→PEC,
  escenarios de subcontratación por unidad o alzado.
- `ppto-db`: esquema SQLite v1, migraciones, revisiones independientes,
  bloqueo de revisiones y auditoría.
- `ppto-cli`: `ppto demo` con el caso de validación de suelo radiante.
- Documentación de arquitectura, reglas de cálculo, ADR 0001–0005 y matriz BC3.
- Gobernanza: plantillas de Issues y PR, CODEOWNERS, CI en Linux y Windows,
  comprobación de licencias.
