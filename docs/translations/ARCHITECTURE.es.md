# Arquitectura QuickSpace

[English](ARCHITECTURE.en.md) · [普通话](ARCHITECTURE.cmn.md) · [हिन्दी](ARCHITECTURE.hi.md) · [Español](ARCHITECTURE.es.md) · [العربية الفصحى](ARCHITECTURE.ar.md) · [Français](ARCHITECTURE.fr.md) · [বাংলা](ARCHITECTURE.bn.md) · [Português](ARCHITECTURE.pt.md) · [Bahasa Indonesia](ARCHITECTURE.id.md) · [اردو](ARCHITECTURE.ur.md) · [Русский](ARCHITECTURE.ru.md) · [Deutsch](ARCHITECTURE.de.md) · [日本語](ARCHITECTURE.ja.md) · [Naijá](ARCHITECTURE.pcm.md) · [مصرى](ARCHITECTURE.arz.md)

[QuickSpace README](../readme/README.es.md)

Target v1.0 es un iniciador de directorio local para Windows 11 x64. Las restricciones de productos y los formatos de datos se especifican en [especificación del proyecto](SPEC.es.md). Las partes implementadas se enumeran en [mapa de carreteras](ROADMAP.es.md).

## Límites de la aplicación

| capa | Responsabilidad y límites |
|---|---|
| WebView2 y Vite | Vite recopila HTML, CSS, JS y recursos locales desde `src/` hasta `dist/`. WebView2 muestra el ensamblaje incrustado. Sólo en modo de desarrollo la ventana accede a Vite en el loopback. |
| Interfaz en Vanilla JS | Diseño, cuadros de diálogo, filtro, pestaña seleccionada, foco, tarjetas visibles. La búsqueda funciona en base a datos ya cargados. JS obtiene la versión a través de la API oficial de Tauri. |
| Rust y Tauri 2 | Un proceso posee la configuración, la ventana nativa, la bandeja y la integración de Windows. El código de inicio se encuentra en `src-tauri/src/main.rs`. Se asignan pequeños módulos a medida que se implementan. |
| Frontera IPC | Para cada operación existen tipos explícitos de argumentos y resultados. Rust verifica valores, relaciones y rutas válidas. El error contiene un código estable y un mensaje claro en ruso. En el primer paso, la ventana `main` solo necesita permiso para leer la versión. |

## Flujo de datos

Cuando se inicia, la ventana recibe una instantánea de `{config, restored}` a `get_config`. La bandera de recuperación le permite notificar al usuario. El módulo `src/js/library.js` muestra pestañas y filtra esta instantánea en la memoria. `src/js/categories.js` llama a `create_category` y `edit_category`, luego solicita la instantánea actual. SortableJS le pasa a Rust una lista ordenada de UUID. La tienda comprueba su integridad en la misma transacción, lo que preserva el orden. La eliminación de una categoría y la eliminación de enlaces a ella también se realizan en una sola transacción.

## Repositorio de esquemas v1

El contenido de las pestañas del sistema se calcula a partir de `favorite` y `lastOpenedAt`. Mostrar "Favoritos" está configurado en `settings.showFavorites`, mostrar "Recientes" y el historial de grabaciones está configurado en `settings.showRecent`. En el nuevo perfil, ambos valores son `false`. Al leer el esquema anterior v1, al campo que falta `showFavorites` se le asigna el valor `false`. Después de abrir con éxito en Explorer, `library.rs` vuelve a verificar que la ruta coincida con el acceso directo y registra la hora si el historial está habilitado.

`availability.js` a `IntersectionObserver` pone en cola las tarjetas que caen en el área de desplazamiento. El comando `check_saved_folder` toma un UUID y devuelve la ruta verificada junto con el resultado. La verificación de metadatos se realiza después de que se libera el bloqueo de almacenamiento. Se ejecutan hasta tres comprobaciones simultáneamente. El resultado se reutiliza durante 30 segundos y se actualiza la próxima vez que se muestra la tarjeta. No hay ningún temporizador de sondeo de disco.

`cards.rs` acepta campos de acceso directo editables hasta `save_card`. Las comprobaciones de directorio se realizan en el subproceso de trabajo antes de adquirir el bloqueo de almacenamiento. La comparación y escritura de rutas se producen en una sola transacción. El frontend muestra una advertencia y envía una confirmación por separado para el duplicado y la ruta inalcanzable. El ID, el orden y la hora de creación de una tarjeta existente se conservan cuando se edita.

`change_cards` acepta eliminaciones, cambios de categoría e intercambios de UUID. Al ordenar dentro de una categoría, Rust reorganiza solo las posiciones que ocupa en el orden general. La transferencia de directorio externo a WebView abre el mismo formulario que la entrada manual y la selección del sistema. SortableJS controla la clasificación dentro de la cuadrícula en el modo `forceFallback`. [Eventos de arrastre de Tauri](https://v2.tauri.app/reference/javascript/api/namespacewebview/#ondragdropevent).

`models.rs` lee el encabezado `schemaVersion` antes de analizar los campos, luego verifica los tipos, valores y referencias. La versión 1 es el primer esquema de datos publicado. Cuando la próxima versión esté disponible, la conversión de la v1 se agrega al administrador `decode` con una prueba para garantizar que se conserven los datos de la versión anterior. Actualmente, una versión numérica desconocida deja de cargarse y restaurarse encima de este archivo.

`config.rs` obtiene el directorio de la API Tauri Path. Cada solicitud lee datos en un hilo de trabajo. Un mutex de una única instancia de aplicación cubre el ciclo de lectura, modificación, verificación y escritura. Después de la validación, Rust escribe la configuración anterior en una copia de seguridad y luego reemplaza el archivo principal. Para cada reemplazo, se crea un archivo temporal en el mismo directorio, se llama a `sync_all` y luego a `persist`. El error se devuelve al código de llamada antes de que se confirme la operación. Si ambos archivos están dañados, se guardan para su recuperación manual.

## Integración del sistema de etapa 2

`main.rs` conecta primero la instancia única. Al volver a ejecutar, los elementos del menú en `tray.rs` y el controlador de claves en `shortcuts.rs` acceden al mismo controlador en `window.rs`. Tiene en cuenta el espacio de trabajo, los DPI y el método de ubicación guardado. Para el modo Cursor cercano, el monitor está determinado por el puntero. La combinación guardada se lee desde la configuración y el resultado de su registro en Windows está disponible a través de `current_shortcut`.

En `folders.rs`, el comando `pick_card_path` devuelve el directorio o la ruta EXE seleccionada en el cuadro de diálogo del sistema al formato de tarjeta. Al abrir una tarjeta guardada, `open_saved_folder` obtiene su ruta del almacenamiento mediante UUID. El módulo `targets.rs` verifica el tipo de destino en el hilo de trabajo. El directorio se abre con la acción de Windows `explore`, el enlace HTTP/HTTPS con la acción `open`, el programa local con `Command::new` con la ruta completa al EXE y sin argumentos. La disponibilidad del sitio no se verifica mediante una solicitud de red. El cuadro de diálogo del sistema y el editor de categorías hacen una pausa para ocultar la ventana cuando se pierde el foco. Cuando se muestra la ventana, el evento `launcher-shown` devuelve el foco a la búsqueda. Los cambios de altura del contenido se pasan de `ResizeObserver` a `window.rs`, donde el tamaño se limita al área activa del monitor.

## Soluciones para los próximos pasos

- **Cambios de configuración y sistema.** `settings.rs` serializa los cambios de configuración junto con el registro combinado y la alternancia de ejecución automática. Si falla al guardar, restaura los valores anteriores del sistema. `autostart.rs` establece `auto-launch` en el modo `CurrentUser`. La entrada Ejecutar es propiedad del usuario actual incluso en un proceso elevado. Al leer, se tiene en cuenta el cierre a través del administrador de tareas. El desinstalador de NSIS elimina la entrada de la misma partición HKCU.
- **Intercambio de configuración.** `data.rs` acepta la operación y se selecciona la ruta en el diálogo del sistema. Antes de confirmar la importación, Rust valida el archivo y guarda el estado actual en una copia de seguridad. Antes del reemplazo, se vuelve a verificar el estado debajo de la cerradura. El último parámetro de pestaña acepta el UUID de la categoría de usuario, la tecla de pestaña calculada o `null`.
- **Ventana.** El proceso residente separa mostrar, ocultar y salir explícitamente. La posición se calcula en el área de trabajo del monitor activo, teniendo en cuenta los DPI. Cuando se muestra, el foco vuelve a la búsqueda. Mientras el diálogo o la edición están abiertos, se bloquea la ocultación debido a la pérdida de enfoque. Vemos el primer lanzamiento, se aplica la ejecución automática oculta de acuerdo con la configuración.
- **Almacenamiento.** Rust obtiene el directorio de datos a través de la API Tauri Path. `config.json` contiene `schemaVersion`, configuraciones, categorías y tarjetas con UUID y orden estables. Las tarjetas sin categoría tienen `categoryId: null`. Todo, Favoritos y Recientes son vistas calculadas. El historial de aperturas se deriva de `lastOpenedAt` después de una apertura exitosa.
- **Integridad.** Los cambios pasan por un propietario de registro. El estado validado se guarda en un archivo temporal al lado del principal, luego se reemplaza el archivo de destino, teniendo en cuenta la semántica de reemplazo en Windows. Se almacena el último `config.backup.json` válido. Los bytes dañados se almacenan por separado antes de restaurarlos. Una versión futura del esquema debe bloquear explícitamente las escrituras. Las importaciones se verifican y se prepara una copia antes de confirmar el reemplazo.
- **Velocidad.** Verifique la disponibilidad a pedido, limite el número de verificaciones simultáneas, descarte los resultados obsoletos. Arrastrar y soltar elementos a través de SortableJS utiliza el orden interno de las tarjetas. Las carpetas externas llegan a través del evento Tauri. Ambas rutas de entrada se verifican juntas en Windows.
- **Recursos y distribución.** Lucide se incluye en la compilación local con íconos separados. La fuente del sistema es Segoe UI. El paquete de destino es NSIS EXE x64, el usuario final necesita WebView2. La v1.0 carece de la parte del servidor, páginas externas, telemetría y actualizaciones automáticas.

La búsqueda utiliza cadenas de título, ruta y categoría preparadas. La tarjeta conserva su nodo DOM entre solicitudes. Cuando la configuración cambia, la interfaz actualiza el índice y restablece la caché del nodo.

El instalador de NSIS para el usuario actual incluye el paquete WebView2 independiente. Al iniciar, `runtime.rs` primero verifica la detección predeterminada de WebView2. Si el gestor de arranque no encuentra un entorno instalado y la ruta no se especifica explícitamente, QuickSpace verifica el directorio del sistema Microsoft EdgeWebView en Archivos de programa (x86) y especifica la versión más reciente encontrada para su proceso. [Opciones del cargador WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/webview2-idl).

Materiales de referencia para el desarrollo. [Configuración Vite](https://v2.tauri.app/start/frontend/vite/) · [Capabilities](https://v2.tauri.app/security/capabilities/) · [Requisitos de Windows](https://v2.tauri.app/start/prerequisites/).

## 1.2.0 · 2026-12-09

Rust y la interfaz comparten un catálogo local de traducciones. El idioma elegido se guarda en `settings.language`.
