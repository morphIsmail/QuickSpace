# Comprobando QuickSpace

[English](TESTING.en.md) · [普通话](TESTING.cmn.md) · [हिन्दी](TESTING.hi.md) · [Español](TESTING.es.md) · [العربية الفصحى](TESTING.ar.md) · [Français](TESTING.fr.md) · [বাংলা](TESTING.bn.md) · [Português](TESTING.pt.md) · [Bahasa Indonesia](TESTING.id.md) · [اردو](TESTING.ur.md) · [Русский](TESTING.ru.md) · [Deutsch](TESTING.de.md) · [日本語](TESTING.ja.md) · [Naijá](TESTING.pcm.md) · [مصرى](TESTING.arz.md)

[QuickSpace README](../readme/README.es.md)

### Versión 1.1.2: iconos y colores

En WebView2 nativo, verificamos que los 20 íconos SVG estuvieran visibles al abrir el formulario, que no hubiera selección de color del sistema, que 24 muestras coincidieran en ambos formularios y que la vista previa estuviera actualizada. Se han creado tarjetas de carpetas, sitios y categorías. Después del reinicio se comprobó la lectura de los iconos y colores seleccionados. Cuando cambia el nombre de una tarjeta y categoría con los mismos colores personalizados, se conservan ambos colores. Pasó las 19 pruebas de Rust.
### Versión 1.1.0 - programas y sitios

En WebView2 en Windows, el botón "Agregar acceso directo" abrió el formulario y "Seleccionar EXE..." abrió el cuadro de diálogo de selección de archivos del sistema. De él se seleccionó un programa de prueba con un espacio y cirílico en el nombre. Al hacer clic en la tarjeta guardada se inició el programa, lo cual fue confirmado por el archivo de control que creó. En la segunda tarjeta, la dirección HTTP se ingresó manualmente. Después del clic, el servidor de prueba recibió una solicitud del navegador con la ruta y los parámetros esperados. Completó 19 pruebas de Rust, incluida la verificación de formatos de destino y la lectura de tarjetas antiguas.
## Etapa 1: procedimiento de verificación en Windows

1. En un directorio de trabajo limpio con fuentes, ejecute `npm.cmd ci`. Marque `node -v`, `cargo -V`, `rustc -Vv` y `npm.cmd run tauri -- info`. La arquitectura de destino es x86_64 MSVC.
2. Ejecute `npm.cmd run build`. Marque `dist/index.html` y JS/CSS local. El lanzamiento `npm.cmd run dev` debe tener la misma dirección que `build.devUrl`.
3. Ejecute `npm.cmd run tauri -- dev`. Espere a que aparezca la ventana de QuickSpace, lea el mensaje "Tus carpetas favoritas siempre están a mano" y la versión 1.0.0. El mapeo de versiones verifica la llamada desde JS a través de IPC permitido. Cierra la ventana y espera a que se detenga el Vite. (RU: «Ваши любимые папки всегда под рукой»)
4. Ejecute `npm.cmd run tauri -- build --no-bundle`. Ejecute `src-tauri/target/release/quickspace.exe` cuando el servidor de desarrollo esté detenido. Consulta el mismo texto, icono, versión y cierre normal del proceso.
5. Compruebe si [`SPEC.md`](../../translations/SPEC.es.md) y [`docs/SPEC.md`](SPEC.es.md) coinciden usando SHA-256. Registre versiones, observaciones y errores en el registro a continuación.

## Matriz para los próximos pasos

| Etapas | cheques |
|---|---|
| 2, 7 | Primer lanzamiento y repetido, una instancia, mostrar y ocultar de la bandeja y usar la clave global, manejar un conflicto, abrir el Explorador, perder el foco, trabajar con cuadros de diálogo modales, salida explícita. |
| 3 | Pruebas automáticas de Rust para modelos, validación, migraciones, versión desconocida, primera y segunda lectura, escrituras en competencia, fallas de escritura, recuperación de una copia y guardado de un original dañado. Consultar directorios temporales. |
| 4, 5 | CRUD de categorías y tarjetas, desvinculación de categorías, orden al reiniciar, arrastrar y soltar interno desde el explorador, búsqueda de campos y restauración de pestañas. Autotests de operaciones básicas con tarjetas. Selección de carpeta del sistema, ruta manual, duplicar, cancelar, error de acceso. La eliminación de un acceso directo conserva el contenido del directorio de prueba. |
| 5, 6 | Carpetas locales con espacios y cirílico, disco externo, carpeta UNC inaccesible, capacidad de respuesta cuando el dispositivo está desconectado. Favoritos, tres tipos de tarjetas, historial de hasta 10 entradas, borrado y desactivación del historial. Flechas, Enter, Esc, Tab y combinaciones §13 dentro y fuera de los campos de entrada. |
| 7 | Temas, opacidad y legibilidad, guardar configuraciones después del reinicio, ejecución automática con consentimiento, restablecer. Importe y exporte a través de cuadros de diálogo del sistema, copia de seguridad, cancelación y archivo no válido. |
| 8 | Windows 11 x64 sin Node/Rust, instalación y desinstalación de NSIS, ejecución sin conexión, múltiples monitores, escala 100%, 125%, 150% y 200%. Con 500 tarjetas, mida la apariencia de una ventana que ya se está ejecutando (objetivo ≤200 ms), búsqueda (objetivo ≤50 ms), cambio de pestañas, carga en segundo plano y memoria. |

## Registro de pruebas

### Versión 1.1.3: mover pestañas de categorías

En una ventana nativa de Windows, se probaron colecciones con 1, 6 y 60 categorías con anchos de 360 ​​y 720 píxeles lógicos. En una prueba con 60 categorías, las pestañas ocupaban 31 y 14 líneas, respectivamente. No hubo desbordamiento horizontal, incluido el título largo sin espacios. En los seis casos, al hacer clic en la última pestaña se filtraron las tarjetas, dejando visible la fila inferior de la ventana. Pasó las 19 pruebas de Rust.

### Versión 1.1.1 - menús contextuales

En una ventana nativa de Windows, al hacer clic derecho en el fondo del encabezado no se abría el menú. Al hacer clic derecho en la tarjeta se abrió su menú, desde el cual se accedió exitosamente al formulario de edición. En el campo de búsqueda, los comandos "Copiar" y "Pegar" se verificaron a través del menú estándar de WebView2 leyendo el portapapeles y el valor final del campo. Faltaban "Guardar como" e "Imprimir" en el menú. La entrada de voz se mostró en el subelemento "Otras herramientas". Se pasaron las 19 pruebas de Rust.

### Versión 1.0.2: visibilidad de las pestañas del sistema

En un perfil de Windows separado, ambas casillas de verificación están desmarcadas en el primer inicio. En la sección "Datos", se marcan las cuatro combinaciones de configuraciones. Cuando oculta la pestaña Favoritos activa, se selecciona la pestaña Todos. Después de un reinicio, se restableció la elección del usuario. La configuración anterior sin el campo `showFavorites` cargado con Favoritos ocultos y el valor `showRecent` guardado. Pasó las 18 pruebas de Rust.

### Versión 1.0.1 - panel superior

En una ventana nativa de Windows con un perfil separado, se verificó el orden de los botones de la barra superior: agregar carpeta, categoría, configuración, ocultar. Se rechazó un intento de llamar al comando eliminado `choose_and_open_folder` a través de IPC. Se creó una tarjeta de catálogo temporal utilizando el formulario. Al hacer clic en la tarjeta, se abrió ese directorio exacto en Explorer y se actualizó el historial. Se pasaron las 18 pruebas de Rust.

### 7 y 8 de diciembre de 2026 – Etapa 8

La versión se creó usando el comando `npm.cmd run tauri -- build --bundles nsis` en MSVC x64. Pasó la compilación de Vite, `cargo fmt` y 18 pruebas de Rust con `--locked --offline`. Una nueva prueba de regresión comprueba la lectura de la rama de ejecución automática que falta en un perfil de Windows limpio.

| comprobar | Resultado medido |
|---|---|
| Tecla de acceso rápido para 500 tarjetas | 15 visualizaciones de una ventana que ya se está ejecutando. Desde presionar hasta `IsWindowVisible` mediana 13,1 ms, máximo 28,4 ms con un objetivo de 200 ms. |
| Buscar en WebView2 | 500 tarjetas, 10 categorías, 30 consultas con 0, 1, 50 o 500 resultados. Desde el evento de entrada hasta el cálculo del diseño, un máximo de 18,2 ms. Hasta el siguiente fotograma, mediana 10,0 ms, percentil 95 24,3 ms, máximo 24,8 ms con un objetivo de 50 ms. Este es el tiempo hasta el cuadro de devolución de llamada, sin medir la salida de píxeles del monitor. Antes de almacenar en caché nodos y cadenas de búsqueda, una sola muestra alcanzaba los 154,5 ms. |
| Cambio de pestaña y consumo en reposo | 12 interruptores con recálculo de diseño, mediana 11,1 ms y máximo 14,1 ms. Después de ocultarse, los siete procesos QuickSpace y WebView2 combinados utilizaron 285,5 MiB de memoria privada y 0,047 s de tiempo de CPU en 5 s. En esta ejecución, WebView2 estaba ejecutando el puerto de prueba de diagnóstico. |
| Pantallas | En tres pantallas físicas, al 100%, apareció una ventana de 720x600 en el centro del espacio de trabajo de visualización de la aplicación activa. Con coeficientes WebView2 de 1, 1,25, 1,5 y 2 se comprobó la accesibilidad de la línea de fondo y la ausencia de desbordamiento horizontal. |
| Unidad conectable | En Windows aislado, se crea un VHDX separado con un volumen NTFS y un archivo de control. La tarjeta abrió el directorio Q: en Explorer. Después de desconectar el volumen, QuickSpace mostró un mensaje de no disponible. Después de volver a conectarse, la misma tarjeta volvió a abrir el directorio y se conservó el contenido del archivo de control. No se utilizó ningún medio USB físico en la ejecución. |

Las comprobaciones de recopilación y búsqueda se realizaron en una versión de lanzamiento con un identificador de perfil independiente. Las correcciones posteriores se referían a la inicialización y ejecución automática de WebView2. Para repetir la medición, prepare 500 accesos directos en 10 categorías en un perfil de prueba, alterne la solicitud por un prefijo común, una categoría, un nombre y el texto faltante con limpieza de líneas. Mida por separado la apariencia de HWND y la respuesta de WebView2.

Las comprobaciones del artículo 30 para los primeros siete pasos se detallan a continuación. La etapa 2 cubre las teclas de acceso rápido y la ventana del sistema, la etapa 3: guardar y restaurar, las etapas 4 y 5: categorías, tarjetas y arrastrar y soltar. La etapa 6 incluye una ruta UNC inaccesible, la etapa 7: configuración, importación, exportación e inicio de sesión en Windows.

**Instalación y eliminación.** En Windows Sandbox con Windows 11 Enterprise x64 (compilación 26100), la red está deshabilitada, faltan Node.js, Cargo, Rust y MSVC del PATH. El NSIS final instaló la aplicación en `%LOCALAPPDATA%\QuickSpace`. Sin configurar externamente la ruta del entorno, WebView2 158.0.4370.61 cargado. Recibí una colección vacía y una oferta de inicio automático ruso. Después de hacer clic en "Habilitar", el comando de inicio se registró en HKCU. Al reiniciar el invitado Windows y volver a iniciar sesión, se inició el EXE instalado con `--autostart` con la ventana oculta. Un reinicio mostró una instancia funcional. Después de salir a través de la bandeja y eliminar silenciosamente, desaparecieron el EXE, el desinstalador, la entrada de programas instalados, el comando de ejecución automática y el acceso directo del menú Inicio. El SHA-256 del archivo de configuración permaneció igual, el archivo de control en el volumen montado se conservó.

**Correcciones basadas en los resultados de la ejecución.** En la imagen original de Sandbox, el registro de WebView2 indicó que faltaba la versión 157 cuando había archivos de la versión 158. Al principio la ventana no se abrió. Una búsqueda de respaldo del entorno del sistema permitió que la aplicación se ejecutara en la imagen recreada. En el primer intento de habilitar la ejecución automática, la ausencia del valor Ejecutar se interpretó incorrectamente como un error. Se corrigió el procesamiento del código HRESULT y se repitió el script en un perfil limpio. La instalación de Runtime desde cero en una máquina donde WebView2 está completamente ausente no se confirma por separado. Al intentar eliminar el registro heredado en la primera imagen, se produjo el error de actualización de Microsoft Edge `0x80040902`; era una imagen con archivos Runtime preexistentes.

**Artefacto.** `QuickSpace_1.0.0_x64-setup.exe`, 300.951.473 bytes. SHA-256 `1EEEF32CBDEB6D714316A6F8B605115F3AFE2694BBF563FC426FD5D24A5638C6`. El resultado de la verificación de Authenticode es `NotSigned`.

**Escala nativa, 8 de diciembre de 2026.** En el monitor físico DISPLAY1, se configuran secuencialmente cuatro escalas del sistema. En cada modo, encima de otra ventana activa, la tecla de acceso rápido activa QuickSpace con una colección aislada de 500 tarjetas. Las dimensiones se obtienen a través de `GetWindowRect` en el contexto de Per-Monitor DPI Aware V2, DPI - a través de `GetDpiForWindow`.

| Escala Windows | DPI de ventana | Tamaño de ventana en píxeles físicos | Tamaño del área de WebView2 en píxeles CSS |
|---|---:|---:|---:|
| 100% | 96 | 720 × 600 | 720 × 600 |
| 125% | 120 | 900 × 750 | 720 × 600 |
| 150% | 144 | 1080 × 900 | 720 × 600 |
| 200% | 192 | 1440 × 1200 | 720 × 600 |

En todos los modos, la ventana se abrió en el centro del área de trabajo de la pantalla seleccionada. Toda la línea inferior es visible y no hay desbordamiento horizontal. Al ingresar al “Proyecto 123” se dejó una tarjeta, al borrar se devolvieron las 500. Los botones de configuración y cierre del cuadro de diálogo procesaron los clics. Después de la ejecución, DISPLAY1 vuelve al 100%. La relectura de la configuración confirmó la escala original de las tres pantallas. Se completa la etapa 8. (RU: «Проект 123»)

### 7 de diciembre de 2026 - etapa 7

En Windows 11 x64, se completaron 17 pruebas de Rust (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), una compilación de Vite y una compilación de lanzamiento de Tauri. Dos nuevas pruebas verifican la posición en el cursor y en la parte superior del espacio de trabajo con un zoom del 150%, así como el contenido de la copia de seguridad antes de que se confirme la importación.

| comprobar | Resultado |
|---|---|
| Cambiar tema, opacidad, ancho, alto y posición en WebView2 | El tema de apariencia cambió con éxito. Con un ancho de 640 y una altura máxima de 480 píxeles lógicos, WebView alcanzó el ancho especificado y cumplió con la restricción de altura. El JSON cargado contenía los valores seleccionados. |
| Registro combinado y conflicto. | Establezca en `Ctrl+Alt+F8`. La prueba se realizó `Ctrl+Alt+F9` por adelantado a través de Windows. Un intento de reemplazo mostró un error, pero las combinaciones guardadas y registradas permanecieron `Ctrl+Alt+F8`. |
| Errores de exportación, cancelación e importación | Se verificaron los cuadros de diálogo del sistema para guardar y seleccionar un archivo, deseleccionar y cancelar el reemplazo, falla con una versión desconocida del esquema de datos y con un conflicto de claves para la configuración importada. El hash del archivo de trabajo se conservó en caso de fallos. |
| Restablecimiento y recuperación | El reinicio devolvió el ancho a 720 y la clave estándar, conservando el UUID de la tarjeta. La importación inversa del JSON exportado restauró el archivo original byte por byte. La copia de seguridad coincidía con el estado inmediatamente antes de la importación. Después de reiniciar, se restableció la categoría seleccionada. |
| Explorador y bandeja | Se abre el directorio de datos de compilación de prueba. Los elementos de la bandeja abrieron el formulario de adición y configuración. El comando "Salir" completó el proceso normalmente. |
| Primero inicie e inicie sesión en Windows | En un Sandbox de Windows separado, se marca el EXE de versión normal. Al principio la ejecución automática estaba deshabilitada. Al hacer clic en Habilitar se creó una entrada de inicio con la ruta al EXE y el argumento `--autostart`. Después de reiniciar el sistema operativo invitado e iniciar sesión nuevamente, el proceso apareció en la sesión del usuario con una ventana oculta. Al reiniciar se mostró esta ventana. Al deshabilitar la ejecución automática a través del menú de la bandeja nativa se eliminó la entrada de Windows. |

La imagen invitada contenía archivos WebView2, pero la aplicación inicialmente informó que faltaba el Runtime. Para comprobarlo, en el perfil de invitado indicó explícitamente el directorio del motor instalado mediante `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`. Después de la verificación, se completa el Sandbox único. Las pruebas del escritorio principal se realizaron con una ID de aplicación y una colección de pruebas independientes.

### 7 de diciembre de 2026 - etapa 6

En Windows 11 x64 ejecutamos 15 pruebas de Rust (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), una compilación de Vite y una compilación EXE. Una nueva prueba de historial probó el límite de diez registros, abriendo una ruta guardada una vez, deshabilitando la grabación y borrando y guardando tarjetas favoritas. La versión EXE cargó la interfaz incorporada por sí sola y salió normalmente a través de la bandeja.

Los scripts funcionales se ejecutan en WebView2 con un perfil separado. La colección original tenía 14 tarjetas, incluido un directorio con cirílico y un espacio, una ruta a la que le faltaba una letra de unidad y un recurso UNC inexistente en `127.0.0.1`.

| Escenario | Resultado observado |
|---|---|
| Agregue una tarjeta a favoritos a través del menú, vaya a la pestaña del sistema, reinicie y desmárquela. | La pestaña mostraba la misma tarjeta. Se conservan la categoría UUID y el tamaño de la colección. Al desmarcar la casilla de verificación, los favoritos volvían a un estado vacío. |
| Abra una ruta inaccesible, luego seleccione un directorio existente usando la tecla Enter. Consulta la pestaña con el historial previamente llenado. | El error de apertura se mostró en la ventana y la hora de apertura de la ruta faltante se dejó en blanco. Explorer abrió el directorio seleccionado. Después de una apertura exitosa, su carta se convirtió en la primera de una lista de diez cartas. |
| Desactive el historial, bórrelo, abra la tarjeta nuevamente y reinicie el EXE. Luego habilite la grabación del historial. | Cuando estaba deshabilitada, la pestaña desaparecía. Las fechas de apertura quedaron en blanco después de la limpieza y reapertura. Después de encenderlo, apareció una pestaña vacía. |
| Cambie el mosaico al modo compacto y la lista. Reinicie la aplicación. | En modo compacto, el tamaño del icono era de 18 píxeles lógicos. La línea de la lista mostraba la ruta guardada. Después de reiniciar, la lista fue restaurada. |
| Muestre tarjetas a las que les falta una letra de unidad y un directorio de red inaccesible. | Ambos estaban marcados como "No disponibles". La extracción física de una unidad USB en esta prueba se simuló porque faltaba una letra de unidad. |
| Envíe atajos y teclas de navegación a través del protocolo WebView2. | Comprobó el enfoque de búsqueda, abrió el formulario y la configuración, navegó por pestañas y tarjetas, Intro, Tabulador y Esc. En la forma abierta, la combinación de pestañas de cambio no cambió el contexto. |

La primera ejecución reveló la dependencia de Enter de la activación del botón estándar en WebView2. Después de procesar explícitamente la clave, una segunda ejecución verificó tanto el error de apertura como el inicio exitoso de Explorer.

### 7 de diciembre de 2026 - etapa 5

El equipo realizó 14 pruebas de Rust en Windows 11 x64, incluidas dos nuevas pruebas CRUD para operaciones de acceso directo y clasificación. El comando `npm.cmd run tauri -- build --no-bundle` creó la interfaz de Vite y un EXE independiente. Para las pruebas funcionales, se utilizó un segundo EXE con un identificador de aplicación independiente y directorios con espacios y caracteres cirílicos. La versión de lanzamiento normal también cargó la interfaz en WebView2 y se completó a través de la bandeja.

| Escenario | Resultado |
|---|---|
| Ingrese una ruta existente, seleccione un ícono y un color, cambie el nombre. Vuelva a agregar el mismo camino. | Se sustituyó el nombre de la ruta y se actualizó la vista previa. La segunda tarjeta apareció sólo después de que se confirmó la advertencia. |
| En el formulario, haga clic en "Seleccionar carpeta...", seleccione una subcarpeta en el cuadro de diálogo del sistema y guárdela. Luego haga clic en la tarjeta del directorio principal. | La ruta y el nombre seleccionados aparecen en el formulario. Un clic en la tarjeta guardada abrió el directorio correcto en Explorer y ocultó el iniciador. |
| Muestre la ventana nuevamente y arrastre la carpeta con el mouse desde el Explorador abierto. | Se abrió un formulario con la ruta real y el nombre de la carpeta. Después de guardar y reiniciar, el acceso directo estaba presente en la colección. |
| Arrastre la tarjeta y luego repita el gesto mientras la búsqueda está activa. | Después de la primera transferencia, el orden guardado cambió. El orden se mantuvo durante la búsqueda. La prueba de Rust probó por separado la permutación dentro de la categoría preservando las posiciones de las cartas restantes. |
| Usando el menú contextual, copie la ruta, mueva el acceso directo a una categoría, cambie la ruta para que falte, cancele y luego confirme la eliminación. Intente agregar un archivo normal. | El portapapeles contenía la ruta exacta. El cambio de categoría se mantuvo. El camino inaccesible requería confirmación. Cancelar guardó la tarjeta, la confirmación eliminó el acceso directo. El archivo de control permanece en el disco con el contenido original. Para un archivo normal, el formulario mostró un error. |

Durante la reconstrucción, el archivo de dependencia descomprimido faltaba en la memoria caché temporal de Cargo. Los paquetes se restauraron desde el `Cargo.lock` existente en un caché separado en `src-tauri/target/`, después del cual `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` pasó. En la prueba de diálogo del sistema de Windows, se encontró el mismo AutomationId para un elemento de lista y un botón. La verificación selecciona el botón por tipo de control y confirma el retorno de la ruta a WebView2.

### 7 de diciembre de 2026 - etapa 4

En Windows 11, x64 pasó 12 pruebas de Rust (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), compilación de Vite y compilación EXE hasta `tauri build --no-bundle`. La versión normal EXE cargó la interfaz y la configuración en WebView2 y salió normalmente a través de la bandeja.

Se realizaron pruebas funcionales en un ensamblaje con una ID de aplicación separada. Para la repetición, use una bóveda separada con un esquema v1, dos categorías y dos tarjetas, una en cada una.

| acción | Resultado observado |
|---|---|
| Desde la pestaña "Trabajo", busque "Archivo" por nombre, fragmento de ruta `Photos` y categoría "Descanso", cambiando mayúsculas y minúsculas y agregando espacios. Ingrese una cadena sin coincidencias y luego borre la búsqueda. (RU: «Архив», «Работа», «Отдых») | Para cada uno de los tres campos se encontró una tarjeta de una categoría diferente. Si no hay coincidencias, se muestra "No se encontraron carpetas". Después de la limpieza, la tarjeta "Informes" de "Trabajo" vuelve a estar visible. (RU: «Отчёты», «Папки не найдены») |
| Cree una categoría, cambie su nombre y color, arrastre la categoría existente por el marcador y luego elimine la categoría "Trabajo" con confirmación. Reinicie la aplicación. (RU: «Работа») | Se comprueban el color y el orden guardados. Para "Informes", el valor `categoryId` pasó a ser `null`. Después de reiniciar, ambas tarjetas son visibles en "Todos" y la categoría vacía muestra su mensaje. |
| Abra una tarjeta a la que le falta una ruta local. | Aparece un mensaje en la ventana indicando que el directorio no está disponible. |
| Abra una configuración con 80 tarjetas y 20 categorías. | Cuando se muestra el foco en la búsqueda, la altura de la ventana es de 600 píxeles lógicos. La lista de tarjetas se desplaza verticalmente, las pestañas se desplazan horizontalmente. |

### 7 de diciembre de 2026 - etapa 3

`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` completó 11 pruebas. Todos pasaron, incluidas siete nuevas pruebas de almacenamiento. Las operaciones de corrupción de archivos, escritura simultánea y bloqueo se realizaron en directorios temporales separados.

| Escenario | Resultado |
|---|---|
| Reiniciar | Una vez creada la categoría, la nueva instancia de almacenamiento leyó el mismo UUID y nombre. La copia de seguridad contenía la configuración anterior. |
| Modelos y versiones | Una tarjeta guardada con una ruta UNC inaccesible pasó por un ciclo de lectura y serialización. Se rechazan los campos no válidos, los enlaces y los UUID duplicados. El despachador lee la v1 y rechaza las versiones desconocidas, incluidas las versiones superiores al rango u32. |
| Recuperación | Después de que se dañara el archivo principal, los bytes originales se guardaron por separado y los datos de trabajo se restauraron a partir de una copia. También se ha probado la recuperación en ausencia del archivo principal. Si hay dos archivos dañados y una versión no compatible, se bloquea la grabación. |
| Conflicto y fracaso en la escritura. | Después de 12 consultas simultáneas, todas las categorías se conservaron con números de serie diferentes. El bloqueo del reemplazo de archivos mediante herramientas de Windows resultó en un error estructurado. Se conservó el JSON original, la repetición se realizó después de que se eliminó el bloqueo. |
| Release EXE | Vite y Tauri armaron la solicitud. Con dos lanzamientos consecutivos, WebView2 recibió un esquema v1 sin carpetas ni categorías a través de IPC. La copia de seguridad estaba presente, el SHA-256 del archivo principal coincidía cuando se reinició. Ambos procesos salieron de la bandeja con el código 0. |

### 6 al 7 de diciembre de 2026 – etapa 2

Las comprobaciones se realizaron en Windows 11 x64 con WebView2. La copia de prueba del ensamblaje final se terminó de la bandeja con el comando “Salir”, código de salida 0.

El 7 de diciembre, volvimos a aprobar `cargo fmt --check`, cuatro pruebas unitarias y la versión de lanzamiento de Tauri. Para el EXE resultante, se comprobaron por separado la ventana de inicio, la recepción de la versión a través de IPC, la ocultación con el botón, la visualización con la clave global y la salida de la bandeja. El SHA-256 del archivo escaneado es `45E549F5281520947956DD04A1EC0BE2D1A958B52CEB0543369B3D4714038256`.

| Escenario | Observación |
|---|---|
| clave global | Windows rechazó el registro Ctrl+Alt+Space incluso cuando se detuvo QuickSpace. Ctrl+Alt+Shift+Space está seleccionado en la interfaz. Ese atajo mostró y ocultó la ventana. Un intento repetido de seleccionar una combinación ocupada salvó la que funcionaba. |
| Bandeja y enfoque | Probé dos clics consecutivos en el ícono real en el área de notificación, los comandos "Abrir QuickSpace" y "Salir". Cuando moví el foco al menú contextual, el iniciador desapareció. No hay ningún botón QuickSpace separado entre los botones de la barra de tareas. |
| ciclo de vida | Comprobado ocultar con el botón Esc y la solicitud de cierre del sistema. El segundo EXE salió con el código 0 y mostró la primera ventana de proceso. |
| Explorador y diálogo | El directorio "Comprobar QuickSpace - Carpeta" está seleccionado en el cuadro de diálogo del sistema. La coincidencia de la ruta abierta se comprobó a través del Shell de Windows. Después de abrirlo, el lanzador desapareció. Cancelación marcada y clave global durante la selección. Al ingresar una ruta faltante, Windows mostró un mensaje, el iniciador permaneció visible. (RU: «Проверка QuickSpace — папка») |
| Geometria | En tres pantallas físicas al 100%, la ventana de 720x360 apareció en el centro de los espacios de trabajo de 1920x1032, 2560x1392 y 1080x2512, incluidas las coordenadas negativas. Las escalas 125%, 150% y 200% se verifican mediante prueba de cálculo. La verificación de WebView2 en estas escalas del sistema permanece en la matriz de la Etapa 8. |
| Autopruebas Rust | Las cuatro pruebas cubren el centrado, los límites de tamaño, las rutas no válidas y la distinción entre directorio, archivo y ruta faltante. El comando de reintento es `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline` cuando el caché está lleno. |

### 6 de diciembre de 2026 - etapa 1

Entorno de origen: Windows 11 Education x64, compilación 26300, WebView2 Runtime 158.0.4370.61, sistema Node.js 21.7.3 y npm 10.5.0. Vite 8.4.1 requiere Node.js `^20.19.0 || >=22.12.0`. Node.js 24.22.3 está disponible para desarrollo desde el Codex en tiempo de ejecución local. Cuando verifiqué inicialmente, Rust, MSVC y las bibliotecas SDK de Windows faltaban en las rutas estándar.

| comprobar | Resultado |
|---|---|
| Integridad de las especificaciones técnicas. | Ambos archivos tienen SHA-256 `2B0D7F014BA366ECFE475F8580B09BBC4CC27033C65B2759C6C07BAB3E082764`. |
| Dependencias frontales | `npm ci` en Node.js 24.22.3 se ejecuta mediante un archivo de bloqueo. La primera ejecución del sistema `npm.cmd` seleccionó el Nodo 21 de su directorio y devolvió `EBADENGINE`. Para pruebas puras, npm CLI se ejecuta a través de un Nodo 24 compatible. |
| Servidor de compilación y desarrollo | Vite 8.4.1 reunió HTML, CSS, JS y SVG. Las solicitudes a `/`, `/main.js`, `/styles/base.css` y `/assets/logo.svg` devolvieron HTTP 200 el `127.0.0.1:1420`. |
| Representación del navegador | Un perfil de Edge separado probó el encabezado ruso, la apariencia de SVG de Lucide y el modo de navegador sin IPC. |
| Entorno nativo | Visual Studio Build Tools 2022 (17.14.37906.3), MSVC 14.44 y Windows SDK 10.0.26100.0 instalados. Probado x64 `kernel32.lib` y `rc.exe`. Final `tauri info` confirmada MSVC, WebView2, rustup 1.29.3, Rust/Cargo 1.100.1, objetivo x64 MSVC y versiones acordadas Tauri. |
| Release EXE | `tauri build --no-bundle` salió con el código 0. Se recibió AMD64 PE de tamaño 8,901,120 bytes. Cuando Vite está apagado, la ventana QuickSpace está abierta. WebView2 cargó `http://tauri.localhost`, mostró el título ruso, el logotipo local, el ícono de Lucide y la “Versión 1.0.0” a través de IPC. Cerrar la ventana finalizó el proceso con el código 0. |
| Modo de desarrollo | `tauri dev` inicié Vite y depuré EXE por mi cuenta. En la ventana nativa se comprueba la fuente `http://127.0.0.1:1420`, el mismo texto, icono y versión. Después de un apagado normal, la CLI salió con el código 0. El puerto Vite y los puertos de inspección temporales WebView2 quedaron libres. |
| Objetivo de prueba Rust | `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml` recogió un objetivo de prueba. Hay 0 pruebas unitarias en la fase de inicialización. Las pruebas de modelos y operaciones aparecerán junto con la implementación en las etapas 3 y 5. |

JS API y CLI Tauri 2.13.0 y Lucide 1.88.0 instalados. Se necesitará SortableJS para el paso 5. Tauri 2.13.0 y tauri-build 2.8.0 están corregidos en Cargo.lock. Ambas cajas indican un mínimo de Rust 1,92. Rust y Cargo 1.100.1 se instalan con el perfil mínimo en un directorio temporal. `cargo metadata --offline --locked --no-deps` confirmó la versión, el destino binario y el manifiesto de la aplicación.

Se han cumplido los criterios de la etapa 1. Para la etapa 8 está prevista la prueba de la instalación en Windows limpio y la matriz resultante de escenarios del sistema.

### Repita la prueba con herramientas temporales.

En esta máquina, en la terminal Codex, puede volver a seleccionar el mismo entorno para el proceso actual de PowerShell. Al limpiar el directorio temporal del sistema, utilice una instalación normal de Rust de [README](../readme/README.es.md).

```powershell
$node24 = (Get-Command node.exe -All | Where-Object Source -like '*CodexPrimaryRuntime*' | Select-Object -First 1).Source
$rustTools = Join-Path $env:TEMP 'quickspace-stage1-rust-01a24c98'
$env:CARGO_HOME = Join-Path $rustTools 'cargo'
$env:RUSTUP_HOME = Join-Path $rustTools 'rustup'
$env:Path = (Join-Path $env:CARGO_HOME 'bin') + ';' + (Split-Path $node24) + ';' + $env:Path
$npmCli = Join-Path (Split-Path (Get-Command npm.cmd).Source) 'node_modules/npm/bin/npm-cli.js'
& $node24 $npmCli ci
& $node24 $npmCli run tauri -- dev
```

## 1.2.0 · 2026-12-09

Verificado en Windows 11. El instalador selecciona inglés de forma predeterminada. Se probaron los 15 idiomas y la conservación del idioma al reiniciar.
