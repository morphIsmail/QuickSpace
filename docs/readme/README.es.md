# QuickSpace

[English](README.en.md) · [普通话](README.cmn.md) · [हिन्दी](README.hi.md) · [Español](README.es.md) · [العربية الفصحى](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md) · [اردو](README.ur.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Naijá](README.pcm.md) · [مصرى](README.arz.md)

QuickSpace reúne las carpetas, aplicaciones y páginas web que más usas en una sola ventana de Windows 11 x64.

- Pulsa `Ctrl+Alt+Space` para abrir el lanzador y busca por nombre, ruta o categoría.
- Agrupa los accesos directos por tarea y usa colores e iconos para reconocer cada tarjeta de un vistazo.

![Ventana vacía de QuickSpace con el botón para añadir la primera carpeta](../screenshots/demo-1.jpg)

![QuickSpace con categorías y cuatro tarjetas de acceso directo](../screenshots/demo-2.jpg)

Última actualización del README: 9 de diciembre de 2026.

## Instalación en Windows 11 x64

1. Ejecuta [QuickSpace_1.2.0_x64-setup.exe](../../src-tauri/target/release/bundle/nsis/QuickSpace_1.2.0_x64-setup.exe). El asistente instala la aplicación para el usuario actual. Incluye el instalador sin conexión de Microsoft Edge WebView2 Runtime. QuickSpace carece de firma digital. Elija uno de los 15 idiomas en la primera pantalla del instalador. El idioma predeterminado es el inglés. Puede cambiarlo después en los ajustes.
2. Abre QuickSpace desde Inicio y elige si debe iniciarse con Windows. Pulsa «Añadir carpeta», selecciona un directorio y guarda la tarjeta. La próxima vez, pulsa `Ctrl+Alt+Space`.
3. Para desinstalarlo, elige «Salir» en la bandeja y abre Configuración → Aplicaciones → Aplicaciones instaladas → QuickSpace → Desinstalar. Puedes elegir si se eliminan tus datos. Exporta la colección a JSON si quieres trasladarla.

## Datos locales

Al iniciarse por primera vez, QuickSpace crea una configuración vacía en `%LOCALAPPDATA%\app.quickspace.launcher\config.json`. El archivo contiguo `config.backup.json` conserva el último estado válido anterior al cambio. Si el archivo principal está dañado, guarda sus bytes originales en `config.corrupt-<UUID>.json` y restaura la copia válida. Si no hay copia válida o la versión del esquema es incompatible, muestra un error.

## Uso del lanzador

Al añadir una carpeta o un acceso directo, elige un icono de la cuadrícula y uno de los 24 colores. Las categorías usan la misma paleta. Para conservar un color personalizado anterior al cambiar el nombre, deja los colores sin seleccionar.

«Añadir acceso directo», junto a «Añadir carpeta», acepta la ruta de un programa o la dirección de un sitio. Pulsa «Elegir EXE…» o escribe un enlace con `https://` o `http://`. Dale un nombre y guarda la tarjeta. Al pulsarla, se inicia el programa o se abre el sitio en el navegador predeterminado.

- «Favoritos» y «Recientes» están ocultas al principio. En Ajustes → Datos, activa «Mostrar la pestaña Favoritos» para ver las tarjetas marcadas desde el menú contextual. «Guardar historial de aperturas» activa por separado «Recientes», con los diez últimos accesos abiertos. Ocultar las pestañas conserva las marcas y el historial. Hay un botón para borrar el historial.
- Pulsa el engranaje o `Ctrl+,` para elegir la vista. La lista muestra la ruta completa y la vista compacta sitúa el nombre junto al icono. La elección se conserva al reiniciar. Las carpetas inaccesibles llevan la etiqueta «No disponible».
- `Ctrl+F` enfoca la búsqueda, `Ctrl+N` abre el formulario de alta y de `Ctrl+1` a `Ctrl+9` se seleccionan las pestañas de izquierda a derecha. Desde la búsqueda, ↓ selecciona un resultado. Las flechas recorren las tarjetas, Enter abre la seleccionada y Tab pasa al siguiente control.
- «Gestionar categorías», en la parte superior, permite asignar o editar nombres y colores. Arrastra el tirador izquierdo para reordenarlas. Al borrar una categoría, sus tarjetas siguen en «Todas».
- Pulsa «Añadir carpeta». Pega la ruta, pulsa «Elegir carpeta…» o arrastra el directorio desde el Explorador. Revisa el nombre, la categoría, el icono y el color antes de guardar. Las rutas duplicadas o inaccesibles requieren confirmación adicional.
- Pulsa una tarjeta para abrir la carpeta. El menú del botón derecho permite copiar la ruta, editar la tarjeta, cambiarla de categoría o borrar el acceso directo. Se conserva el contenido de la carpeta en el disco.
- Arrastra una tarjeta para guardar su nueva posición. Dentro de una categoría solo se reordenan sus tarjetas. Borra la búsqueda antes de ordenar.
- Pulsa `Ctrl+Alt+Space` o el icono de QuickSpace en el área de notificación para mostrar u ocultar la ventana. Windows puede colocar el icono entre los ocultos.
- Si Windows no puede registrar la combinación, pulsa «Cambiar combinación» al pie de la ventana. Elige, por ejemplo, `Ctrl+Alt+F8` o restaura `Ctrl+Alt+Space`. La combinación válida se conserva entre sesiones.
- El botón de flecha, Esc y el cierre del sistema ocultan la ventana. Volver a ejecutar el EXE muestra la instancia existente. Para cerrar la aplicación, elige «Salir» en el menú contextual del icono.

## Ajustes y traslado de datos

En el primer inicio puedes activar el arranque con Windows. Después puedes cambiarlo en «General» o desde la bandeja. Con el inicio oculto, tras el primer uso aparece el icono en la bandeja. Muestra la ventana con la combinación, el icono o el EXE.

En «Apariencia» se ajustan el tema, la vista de tarjetas, la anchura, la altura máxima, la posición y la opacidad del fondo. «General» también controla la ocultación de la ventana, la restauración de la pestaña y la confirmación al borrar accesos.

En «Datos» puedes exportar JSON, abrir el directorio de configuración, importar un archivo o restablecer los ajustes. Antes de confirmar la importación, QuickSpace valida el archivo, crea una copia de seguridad e indica cuántas categorías y accesos hay y cómo quedará el arranque automático. El restablecimiento conserva la colección y el historial.

En Ajustes → Datos, selecciona «Vaciar colección…» y confirma. QuickSpace guarda un JSON completo en la subcarpeta `exports` de la carpeta de configuración antes de borrar las tarjetas y categorías. Si falla la exportación, conserva la colección. Usa «Importar JSON…» para restaurarla.

## Preparar el entorno de desarrollo

1. Instala Node.js 24 LTS con npm u otra versión que cumpla `engines.node` en `package.json`. Comprueba `node --version` en el terminal que usarás para compilar.
2. Instala Microsoft C++ Build Tools con «Desarrollo para el escritorio con C++», MSVC x64/x86 y Windows SDK. Comprueba que esté instalado Microsoft Edge WebView2 Runtime.
3. Instala Rust estable 1.94 o posterior con rustup y selecciona `stable-x86_64-pc-windows-msvc`. Comprueba que `rustc -Vv` y `cargo -V` funcionen en PowerShell. [Requisitos de Tauri para Windows](https://v2.tauri.app/start/prerequisites/).
4. Desde la raíz del proyecto, instala las dependencias y comprueba el entorno.

```powershell
npm.cmd ci
npm.cmd run tauri -- info
```

La primera descarga de herramientas y paquetes requiere conexión a internet. La aplicación incluye la interfaz y los iconos.

## Ejecutar en desarrollo

```powershell
npm.cmd run tauri -- dev
```

Tauri inicia Vite en `127.0.0.1:1420` y abre una ventana nativa. Si el puerto está ocupado, libéralo primero. Para trabajar solo con HTML y CSS, ejecuta `npm.cmd run dev` y abre la dirección local indicada. Dentro de la aplicación puedes consultar la versión mediante IPC.

## Compilación

```powershell
npm.cmd run build
npm.cmd run tauri -- build --no-bundle
```

El primer comando comprueba la compilación del frontend en `dist/`. El segundo incorpora los recursos y genera `src-tauri/target/release/quickspace.exe` con MSVC x64. Para ejecutar el EXE bastan Windows 11 x64 y WebView2.

Ejecuta `npm.cmd run tauri -- build --bundles nsis` para crear el instalador. La primera vez, Tauri descarga NSIS y el paquete sin conexión de WebView2. El instalador queda en `src-tauri/target/release/bundle/nsis/`. [Distribución de Tauri en Windows](https://v2.tauri.app/distribute/windows-installer/).

<a id="support"></a>

## Apoyar al autor

Si QuickSpace te ahorra tiempo, puedes apoyar su desarrollo con una aportación voluntaria. ¡Gracias!

Para enviar USDT, selecciona en tu monedero la misma red que figura junto a la dirección.

| Moneda | Red | Dirección de recepción |
|---|---|---|
| USDT | TON | `UQAPT3mmPg193faFVScymcMPNTx5CLhYv63y1b8TnhgLQe54` |
| USDT | Tron (TRC-20) | `TRTkLwjxXET66bApx7ncnsBqMDtgvsR3Eh` |
| USDT | Ethereum (ERC-20) | `0xbC3C33CeA120F0Cb181fB4700C88a79e8aAA8BD9` |
| USDT | Solana | `AnySNuzgcweAEnkvpZTwrbJVh1h1xArejkpPotefeS9F` |
| BTC | Bitcoin | `bc1qq4lfzz2ndj642l4q5rmcxx6cs6f8vkpfv3upcy` |

## Documentación

QuickSpace se distribuye bajo la licencia MIT. Puedes usar, modificar y distribuir el programa, incluso con fines comerciales. Conserva el aviso de derechos de autor y la licencia en las copias o partes sustanciales del programa. Los componentes de terceros se rigen por las condiciones de sus titulares. [Licencia completa de QuickSpace](../../LICENSE.txt).

- [Especificación del proyecto](../../translations/SPEC.es.md) y [copia en la documentación](../translations/SPEC.es.md).
- [Arquitectura y reparto de responsabilidades](../translations/ARCHITECTURE.es.md).
- [Etapas, tareas y criterios de aceptación](../translations/ROADMAP.es.md).
- [Escenarios de prueba, entorno y resultados obtenidos](../translations/TESTING.es.md).
- [Historial de cambios](../../translations/CHANGELOG.es.md) e [instrucciones de desarrollo](../../translations/AGENTS.es.md).
