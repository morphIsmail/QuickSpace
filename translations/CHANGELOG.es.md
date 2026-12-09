# Historia de cambios

[English](CHANGELOG.en.md) · [普通话](CHANGELOG.cmn.md) · [हिन्दी](CHANGELOG.hi.md) · [Español](CHANGELOG.es.md) · [العربية الفصحى](CHANGELOG.ar.md) · [Français](CHANGELOG.fr.md) · [বাংলা](CHANGELOG.bn.md) · [Português](CHANGELOG.pt.md) · [Bahasa Indonesia](CHANGELOG.id.md) · [اردو](CHANGELOG.ur.md) · [Русский](CHANGELOG.ru.md) · [Deutsch](CHANGELOG.de.md) · [日本語](CHANGELOG.ja.md) · [Naijá](CHANGELOG.pcm.md) · [مصرى](CHANGELOG.arz.md)

[QuickSpace README](../docs/readme/README.es.md)

## 1.2.0 · 2026-12-09

Elija uno de los 15 idiomas en la primera pantalla del instalador. El idioma predeterminado es el inglés. Puede cambiarlo después en los ajustes.

## Vaciar la colección

- En Ajustes → Datos, selecciona «Vaciar colección…» y confirma. QuickSpace guarda un JSON completo en la subcarpeta `exports` de la carpeta de configuración antes de borrar las tarjetas y categorías. Si falla la exportación, conserva la colección. Usa «Importar JSON…» para restaurarla.

## 1.1.3

- Las pestañas de categorías se mueven a las siguientes líneas a lo largo del ancho de la ventana. Cuando se alcanza la altura máxima, la lista se desplaza verticalmente junto con las tarjetas.
## 1.1.2

- En formularios para carpetas y accesos directos, los 20 iconos son visibles a la vez. El icono y el color seleccionados se muestran en la vista previa. Las tarjetas y categorías utilizan un único conjunto de 24 colores prediseñados.
## 1.1.1

- Al hacer clic con el botón derecho en los botones de fondo y de inicio ya no se abre el menú del navegador. Hay un menú de acciones con un acceso directo disponible en las tarjetas y los comandos de edición estándar están disponibles en los campos de texto.

## 1.1.0

- Junto a agregar una carpeta, ahora hay un botón "Agregar acceso directo" para programas y sitios web locales de Windows. Estas tarjetas admiten categorías, favoritos, historial y transferencia de colecciones a través de JSON.
## 1.0.2

- En la sección "Datos", puede habilitar por separado la pestaña "Favoritos". En el nuevo perfil, ambas pestañas del sistema están ocultas y el historial de apertura está desactivado. Al actualizar, se utiliza la configuración del historial guardado.

## 1.0.1

- El botón "Abrir carpeta en el Explorador" y el comando de apertura de directorio único asociado se han eliminado del panel superior.
## 1.0.0 - 8 de diciembre de 2026

### Paso 8: Construir para distribución

- Escalas nativas de Windows probadas de 100%, 125%, 150% y 200% en un monitor físico. La ventana mantiene su posición en el centro del área de trabajo, la búsqueda y la configuración están disponibles en las cuatro escalas.
- Se ha compilado un instalador NSIS en ruso para Windows x64 con un paquete WebView2 independiente. Se agregaron instrucciones de instalación, desmontaje y montaje.
- Se ha acelerado la búsqueda y el cambio de pestañas en colecciones grandes. Las cadenas de búsqueda se preparan cuando se carga la configuración y las tarjetas reutilizan sus nodos DOM.
- Se corrigió el inicio con registro desactualizado del entorno del sistema WebView2. La ejecución automática maneja correctamente un perfil de Windows limpio y se registra para el usuario actual. Cuando desinstalas una aplicación, Windows borra su comando de inicio.

### Etapa 7. Configuración e integración con Windows.

- Se han agregado cinco secciones de configuración. Se conservan el tema, la geometría de la ventana, la opacidad del fondo, el comportamiento de apertura y enfoque, la última pestaña y la combinación global. Si hay un conflicto de registro, la combinación anterior sigue funcionando.
- El primer inicio le solicita que habilite la ejecución automática. Desde la bandeja puede abrir el formulario para agregar, ir a configuración y cambiar el inicio junto con Windows.
- Exportar e importar cuadros de diálogo del sistema de uso. Antes del reemplazo, la aplicación verifica los datos y crea una copia de seguridad. Restablecer la configuración guarda categorías, tarjetas e historial.

### Etapa 6. Favoritos, historial y navegación.

- Se agregaron pestañas "Favoritos" y "Recientes". El historial almacena hasta diez atajos abiertos con éxito. Puede desactivar la grabación y borrar el historial guardado.
- Los mosaicos, el modo compacto y la lista con rutas están disponibles en la configuración. El modo de visualización se restablece después del inicio.
- Las tarjetas visibles reciben un indicador de no disponible después de una verificación de antecedentes. Las flechas mueven el foco alrededor de la cuadrícula real, los accesos directos locales abren búsqueda, categorías, agregan formularios y configuraciones.

### Etapa 5. Gestión de tarjetas

- Agregar un acceso directo desde el cuadro de diálogo del sistema, usar la ruta ingresada y arrastrarla desde el Explorador. El formulario ofrece un nombre de carpeta, selección de categoría, 20 iconos, una paleta y un color personalizado con vista previa.
- El menú contextual le permite abrir un directorio, copiar una ruta, cambiar una tarjeta, moverla a una categoría o eliminar un acceso directo. El repositorio distingue entre una ruta duplicada, un directorio inaccesible y un archivo normal.
- El orden de las cartas se mantiene después de arrastrarlas. La clasificación dentro de una categoría conserva las posiciones de las tarjetas restantes en la colección general.

### Etapa 4. Interfaz principal

- Se agregó búsqueda por nombre de carpeta, ruta y categoría, pestañas con etiquetas de colores y una cuadrícula de tarjetas. Al borrar la búsqueda se restaura la pestaña seleccionada.
- En el editor de categorías puedes cambiar el nombre, color y orden de las pestañas. Después de eliminar una categoría, sus accesos directos permanecen en la colección.
- La tarjeta abre el directorio guardado en Explorer. Si la ruta no está disponible, la ventana muestra un mensaje. La altura de la ventana se ajusta al contenido hasta 600 píxeles lógicos y la cuadrícula larga se desplaza.

### Etapa 3. Modelo de datos

- Se agregaron modelos de configuraciones, categorías y tarjetas de esquema v1, verificando UUID, conexiones, orden y valores. Cargar tarjetas guardadas no requiere acceder a las unidades y carpetas de red especificadas en sus rutas.
- Cuando se inicia, la interfaz lee la configuración a través de Rust. Se agregó un comando de creación de categorías escrito para la siguiente etapa.
- La entrada JSON utiliza un archivo temporal, reemplazo atómico y copia de seguridad. La recuperación conserva el original dañado.

### Etapa 2. Integración del sistema

- Se abre una ventana sin marco en el área de trabajo del monitor activo. Visibilidad de alternancia de teclas globales y bandejas. Al reiniciar se activará la instancia existente.
- Si Windows rechaza la combinación predeterminada, puede elegir una diferente para la sesión actual. Un nuevo registro precede a la liberación del anterior.
- El cuadro de diálogo de selección nativa abre el directorio en el Explorador. Mientras el usuario selecciona una carpeta, el iniciador permanece visible. El comando "Salir" en la bandeja finaliza el proceso.

### Etapa 1. Inicialización

- Se agregó la ventana base de Tauri 2, la página de inicio rusa en HTML/CSS y Vanilla JavaScript, el logotipo local y el ícono de Lucide.
- Compilación de Vite configurada, versión de lectura de Tauri y políticas de seguridad separadas para el desarrollo y la interfaz integrada.
- Se han preparado una arquitectura, una hoja de ruta de ocho fases, instrucciones de desarrollo y un registro de revisión.
- El 6 de diciembre de 2026, en Windows 11 x64, se probaron el inicio a través de Tauri dev, el lanzamiento independiente de la versión EXE con Vite desactivado, la recepción de la versión a través de IPC y el cierre regular de la ventana.
