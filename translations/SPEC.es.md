# Especificaciones técnicas - QuickSpace v1.0

[English](SPEC.en.md) · [普通话](SPEC.cmn.md) · [हिन्दी](SPEC.hi.md) · [Español](SPEC.es.md) · [العربية الفصحى](SPEC.ar.md) · [Français](SPEC.fr.md) · [বাংলা](SPEC.bn.md) · [Português](SPEC.pt.md) · [Bahasa Indonesia](SPEC.id.md) · [اردو](SPEC.ur.md) · [Русский](SPEC.ru.md) · [Deutsch](SPEC.de.md) · [日本語](SPEC.ja.md) · [Naijá](SPEC.pcm.md) · [مصرى](SPEC.arz.md)

[QuickSpace README](../docs/readme/README.es.md)

## 1. Información general

**Nombre:** QuickSpace  
**Versión:** 1.0.0  
**Tipo de producto:** Aplicación de escritorio  
**Sistema operativo:** Windows 11, x64  
**Idioma de la interfaz:** Elija uno de los 15 idiomas en la primera pantalla del instalador. El idioma predeterminado es el inglés. Puede cambiarlo después en los ajustes.  
**Licencia:** MIT. El texto completo está en el archivo raíz [`LICENSE.txt`](../LICENSE.txt).

QuickSpace es una aplicación de escritorio liviana para organizar y acceder rápidamente a las carpetas de la computadora local a través de un iniciador visual emergente.

La aplicación le permite crear tarjetas de carpetas, asignarles nombres arbitrarios, distribuirlas en categorías y abrirlas en el Explorador de Windows estándar.

QuickSpace no es un administrador de archivos y no reemplaza al Explorador de Windows.

### Principios básicos

- Minimalismo.
- Alta velocidad.
- Facilidad de uso.
- Interfaz moderna.
- Bajo consumo de recursos.
- Trabajo completamente local.
- No se requiere conexión a Internet.
- Falta de registro y autorización.
- Seguridad de los datos del usuario.
- Posibilidad de una mayor ampliación de la funcionalidad.

---

## 2. Pila de tecnología

Utilice las siguientes tecnologías:

| Tecnología | Propósito |
|---|---|
| Tauri 2.x | La base de una aplicación de escritorio. |
| Rust | Backend e interacción con Windows |
| HTML5 | marcado de interfaz |
| CSS3 | Estilo de interfaz |
| Vanilla JavaScript | Lógica del cliente |
| Vite | Entorno de desarrollo y construcción frontend. |
| JSON | Almacenamiento de datos locales |
| Lucide Icons | Iconos de interfaz |
| SortableJS | Arrastrar y soltar elementos |
| WebView2 | Visualización de la interfaz en Windows |

Utilice versiones actuales estables y compatibles de dependencias.

No utilizar a menos que sea necesario:

- React.
- Vue.
- Angular.
- TypeScript.
- Electron.
- UI-marcos.
- Marcos CSS.
- Bases de datos.
- Servidores externos.
- Servicios en la nube.
- CDN.

Todos los recursos necesarios deben proporcionarse con la solicitud.

Para la integración del sistema, utilice complementos oficiales de Tauri 2 si son adecuados para la tarea.

---

## 3. Caso de uso principal

1. El usuario enciende la computadora.
2. QuickSpace se inicia automáticamente con Windows.
3. La aplicación se ejecuta en segundo plano y aparece en la bandeja del sistema.
4. El usuario presiona la combinación global Ctrl + Alt + Espacio.
5. La ventana de QuickSpace aparece encima de la aplicación actual.
6. El usuario selecciona la categoría deseada o utiliza la búsqueda.
7. El usuario hace clic en una tarjeta de carpeta.
8. La carpeta se abre en el Explorador de Windows estándar.
9. QuickSpace se oculta automáticamente.
10. La aplicación continúa ejecutándose en segundo plano.

La llamada a una aplicación no debería depender del programa que esté abierto actualmente, con la excepción de las restricciones del sistema de Windows.

---

## 4. Ventana principal

La ventana principal es un lanzador de ventanas emergentes compacto.

### Requisitos de ventana

- Sin marco de sistema estándar.
- Sin el encabezado estándar de Windows.
- Esquinas redondeadas.
- La posición predeterminada está centrada en el monitor activo.
- Mostrar encima de las ventanas de aplicaciones normales.
- Falta de un botón separado en la barra de tareas.
- Posibilidad de cambiar tamaños a través de la configuración.
- Soporte para múltiples monitores.
- Funcionamiento correcto al escalar Windows.
- Limitación automática del tamaño del área de trabajo del monitor.
- Esconderse en lugar de finalizar el proceso.

Tamaños predeterminados:

- Ancho: 720 píxeles lógicos.
- Alto máximo: 600 píxeles lógicos.
- La altura depende de la cantidad de contenido.
- Cuando hay una gran cantidad de tarjetas, aparece el desplazamiento vertical.

### Estructura de la ventana principal

1. Panel superior.
2. Campo de búsqueda.
3. Panel de categorías.
4. Cuadrícula de tarjetas.
5. Panel informativo inferior.

---

## 5. Panel superior

Colocar en el panel superior:

- Logotipo de QuickSpace.
- Nombre de la aplicación.
- Botón Agregar carpeta.
- Al lado está el botón "Agregar un acceso directo" para un programa o sitio web local de Windows (a partir de la versión 1.1).
- Botón de gestión de categorías.
- Botón de configuración.
- Ocultar botón de ventana.

Para los botones, utilice los iconos de Lucide.

Cuando pasa el cursor sobre el botón, muestra una breve pista.

---

## 6. Buscar

Coloque el campo de búsqueda debajo del panel superior.

Marcador de posición: "Buscar carpeta..."

### Requisitos

- Enfoque automático al abrir el lanzador.
- Busca en tiempo real.
- Búsqueda que no distingue entre mayúsculas y minúsculas.
- Buscar por nombre de tarjeta.
- Buscar por ruta de carpeta.
- Buscar por nombre de categoría.
- Soporte para alfabeto cirílico y latino.
- Ignore los espacios al principio y al final de la solicitud.
- Botón Borrar consulta de búsqueda.
- Mostrar un mensaje si no hay resultados.

La búsqueda debería funcionar en todas las categorías, independientemente de la pestaña seleccionada.

Al borrar una consulta de búsqueda se restaura la categoría seleccionada previamente.

La búsqueda se realiza únicamente entre las tarjetas guardadas y no en todo el sistema de archivos de la computadora.

---

## 7. Categorías

Las categorías están diseñadas para agrupar tarjetas.

Pestaña Sistema:

- Todas.

Las categorías personalizadas se crean de forma independiente.

Ejemplos de categorías:

- Personales.
- Trabajo.
- Desarrollo.
- Documentos.
- Proyectos.
- Contenido.

No cree categorías y carpetas de demostración en el primer inicio sin el consentimiento del usuario.

### Gestión de categorías

El usuario debe poder:

- Crea categorías.
- Cambiar el nombre de las categorías.
- Eliminar categorías.
- Cambiar color de categoría.
- Cambie el orden de las categorías arrastrando y soltando.

Las categorías se muestran en pestañas horizontales.

Las pestañas de categorías se mueven a las siguientes líneas a lo largo del ancho de la ventana. Si se alcanza la altura máxima, las categorías y tarjetas se desplazan juntas verticalmente.

Las categorías anidadas no se proporcionan en la versión 1.0.

Cuando eliminas una categoría, sus tarjetas no se eliminan, sino que se transfieren al estado "Sin categoría".

---

## 8. Tarjetas de carpeta

La tarjeta es el elemento principal de la interfaz.

### Contenido de la tarjeta

- Icono.
- Nombre de la carpeta.
- Color personalizado.
- Indicador de carpeta no disponible si es necesario.

La ruta completa no se muestra constantemente para no sobrecargar la interfaz.

Cuando pasa el cursor sobre una tarjeta, muestra la ruta completa en una información sobre herramientas.

### Comportamiento

Un clic abre la carpeta en el Explorador de Windows estándar.

No es necesario hacer doble clic.

Si una solicitud para abrir una carpeta tiene éxito, QuickSpace se oculta si la configuración correspondiente está habilitada.

Si hay un error de apertura, la ventana permanece visible y se muestra un mensaje claro.

### Menú contextual de la tarjeta

Al hacer clic derecho, aparece un menú:

- Abrir carpeta.
- Copiar ruta.
- Editar.
- Pasar a categoría.
- Eliminar acceso directo.

Eliminar una tarjeta no debería eliminar la carpeta real ni su contenido.

### Arrastrar y soltar

Utilice SortableJS para cambiar el orden de las tarjetas.

El pedido se guarda automáticamente.

Arrastrar y soltar no debería provocar la apertura accidental de una carpeta.

En el modo de búsqueda activa, la reordenación está deshabilitada.

---

## 9. Agregar una carpeta

Proporcione tres formas de agregar:

1. A través del botón “Agregar carpeta”.
2. Mediante inserción manual de ruta.
3. Arrastrando una carpeta desde el Explorador de Windows a la ventana de QuickSpace.

Para seleccionar una carpeta, utilice el cuadro de diálogo estándar del sistema de Windows.

Para arrastrar y soltar externos, utilice las capacidades de Tauri apropiadas, y no solo arrastrar y soltar HTML basado en navegador.

### Formulario de adición

Campos:

- Título.
- Ruta a la carpeta.
- Categoría.
- Color.
- Icono.

Botones:

- Seleccione una carpeta.
- Ahorrar.
- Cancelar.

### Comportamiento del formulario

Después de seleccionar una carpeta, sustituye automáticamente su nombre real.

El usuario puede cambiar el nombre de la tarjeta.

El nombre de la tarjeta no afecta el nombre de la carpeta real.

Proporcione una vista previa de la tarjeta.

Compruebe que la ruta sea correcta y que la carpeta exista.

Al intentar agregar la misma ruta nuevamente, muestra una advertencia, pero permite la creación de una tarjeta separada cuando el usuario confirma.

Si la carpeta está ubicada en una unidad o recurso de red que no está disponible temporalmente, permita guardarla después de una advertencia.

---

## 10. Editar una tarjeta

El formulario de edición es similar al formulario de adición.

El usuario puede cambiar:

- Título.
- Camino.
- Categoría.
- Color.
- Un icono.

Los cambios se guardan localmente.

Al editar una tarjeta, los archivos y carpetas reales no cambian.

---

## 11. Iconos y colores

Utilice iconos de Lucide.

Proporcione un conjunto de iconos:

- Folder.
- Folder Open.
- File Text.
- Download.
- Image.
- Camera.
- Video.
- Music.
- Code.
- Briefcase.
- Archive.
- Book.
- Graduation Cap.
- Star.
- Heart.
- Hard Drive.
- Globe.
- Terminal.
- Settings.
- Package.

Al agregar y editar carpetas y accesos directos, muestre los 20 íconos en una cuadrícula. Cada ícono tiene una etiqueta de accesibilidad y una información sobre herramientas al pasar el mouse.

La paleta general de tarjetas y categorías incluye los siguientes colores básicos:

- Amarillo.
- Naranja.
- Rojo.
- Rosa.
- Violeta.
- Azul.
- Azul claro.
- Verde.
- Marrón.
- Gris.

Completa el set con limón, ámbar, coral, burdeos, frambuesa, lila, índigo, turquesa, menta, esmeralda, oliva, lima, arena y grafito. En los formularios, elige un color entre estas 24 muestras. Al editar, un color personalizado previamente guardado se guarda hasta que se selecciona uno nuevo.

El icono predeterminado es Carpeta.

El color predeterminado es el oro neutro.

---

## 12. Modos de visualización

Proporciona tres modos.

### Azulejo

- Iconos grandes.
- El nombre está debajo del icono.
- Red adaptativa.
- Modo predeterminado.

### Compacto

- Pequeños iconos.
- El nombre está a la derecha del icono.
- Mayor número de tarjetas en la pantalla.

### Lista

- Icono.
- Título.
- Ruta a la carpeta.
- Una tarjeta por línea.

El modo seleccionado se guarda entre los lanzamientos de la aplicación.

---

## 13. Teclas de acceso rápido globales

Combinación predeterminada:

Ctrl + Alt + Space.

La combinación debe funcionar globalmente a través del mecanismo de registro de teclas de acceso rápido del sistema.

Al hacer clic nuevamente se oculta la ventana.

Prevé cambiar la combinación global en la configuración.

Si hay conflicto con otro programa, muestra un mensaje y sugiere elegir una combinación diferente.

No desactive permanentemente la combinación de trabajo anterior hasta que la nueva se registre correctamente.

### Teclas de acceso rápido locales

| combinación | acción |
|---|---|
| Esc | Cerrar un menú, cuadro de diálogo u ocultar una ventana |
| Enter | Abrir tarjeta seleccionada |
| Flechas | Navegación entre tarjetas |
| Ctrl + N | Agregar carpeta |
| Ctrl + F | Centrarse en el campo de búsqueda |
| Ctrl + 1–9 | Cambiar categorías |
| Ctrl + , | Abrir configuración |
| Tab | Cambiar elementos de la interfaz |

Las teclas de acceso rápido no deberían interferir con la entrada de texto en los formularios.

---

## 14. Bandeja del sistema

La aplicación debe tener su propio icono en la bandeja del sistema de Windows.

Un clic en el icono muestra u oculta la ventana principal.

Menú contextual:

- Abierto QuickSpace.
- Añade una carpeta.
- Ajustes.
- Ejecutar con Windows.
- Salida.

Sólo el comando Salir cierra completamente la aplicación.

Proporciona protección contra la ejecución de múltiples instancias de QuickSpace.

Cuando reinicie la aplicación, active una instancia existente.

---

## 15. Comportamiento de la ventana

QuickSpace debe admitir:

- Ocultar después de abrir una carpeta.
- Ocultar cuando se pierde el foco.
- Ocultar por Esc.
- Ocultar presionando la combinación global nuevamente.
- Restauración cuando se llama desde la bandeja.
- Enfoque automático en la búsqueda.
- Borrar la consulta de búsqueda al volver a abrir.

Cuando el cuadro de diálogo del sistema para seleccionar una carpeta está abierto, editar una tarjeta o cambiar la configuración, la ocultación automática cuando se pierde el foco debe desactivarse temporalmente.

Posición de la ventana:

- Centrado en el monitor activo.
- En la parte superior del monitor activo.
- Al lado del cursor del mouse.

La ventana no debe extenderse más allá del área de trabajo disponible de la pantalla.

---

## 16. Configuración de la aplicación

Los ajustes se dividen en varios grupos.

### generales

- Se ejecuta con Windows.
- Ejecutar en modo sigiloso.
- Ocultar después de abrir una carpeta.
- Ocultar cuando se pierde el foco.
- Recuerda la última categoría seleccionada.
- Confirmar eliminación de tarjetas.

### Apariencia

- Tema ligero.
- Tema oscuro.
- Tema del sistema.
- Modo de visualización de tarjetas.
- Ancho de ventana.
- Altura máxima de la ventana.
- Posición de la ventana.
- Opacidad del fondo de la ventana.

La configuración de opacidad no debe afectar la legibilidad del texto. Si la transparencia de la ventana del sistema no está disponible, utilice un fondo opaco sin errores.

### Teclas de acceso rápido

- Cambiando la combinación global.
- Restaurando la combinación estándar.
- Ayuda sobre combinaciones locales.

### Datos

- Exportar configuración.
- Importar configuración.
- Abra la carpeta de almacenamiento de configuración.
- Restablecer la configuración de la aplicación.

### Sobre el programa

- Nombre de la aplicación.
- Versión actual.
- Breve descripción.

No agregue información de autor ficticio, licencia o enlaces a un sitio inexistente.

---

## 17. Favoritos

Brinda la posibilidad de marcar una tarjeta como favorita.

Para las tarjetas favoritas, utilice una pestaña del sistema separada "Favoritos". De forma predeterminada, la pestaña está oculta. En la sección de configuración "Datos", puede habilitarla marcando la casilla de verificación "Mostrar pestaña Favoritos". Cuando oculta la pestaña, las marcas de la tarjeta se guardan.

La tarjeta sigue perteneciendo a su categoría principal.

Agregar a favoritos no crea una tarjeta duplicada.

---

## 18. Carpetas recientes

Proporcione una pestaña de sistema "Reciente" separada. Cuando lo inicia por primera vez, la grabación del historial se desactiva y la pestaña está oculta. La casilla de verificación "Guardar historial de apertura" permite registrar el historial y mostrar la pestaña independientemente de los "Favoritos".

Mostrar carpetas recientes abiertas a través de QuickSpace.

La cantidad máxima es 10.

Clasificación: desde el más reciente hasta el más antiguo.

No realice un seguimiento de la actividad del usuario en el Explorador de Windows u otros programas.

Prevé deshabilitar el historial y borrarlo.

---

## 19. Comprobar la disponibilidad de la carpeta

La aplicación debe soportar:

- Discos locales.
- Unidades externas.
- Unidades USB.
- Carpetas de red.
- Caminos UNC.
- Carpetas con espacios y cirílico en el nombre.

Si la carpeta no está disponible:

- La tarjeta no se elimina.
- La tarjeta se muestra con un indicador de no disponible.
- Cuando intentas abrirlo, se muestra un mensaje.
- El usuario puede cambiar la ruta.

Las comprobaciones de accesibilidad no deben bloquear la interfaz.

No escanee continuamente el sistema de archivos.

Verifique las rutas de forma asincrónica cuando sea necesario, limitando la simultaneidad de comprobaciones.

Un recurso de red no disponible no debería provocar que el iniciador se congele.

---

## 20. Almacenamiento de datos

Todos los datos se almacenan localmente en formato JSON.

Utilice el directorio de datos de la aplicación del sistema obtenido a través de la API Tauri Path.

No almacene la configuración del usuario en el directorio de instalación del programa.

Estructura sugerida:

```text
QuickSpace/
├── config.json
└── config.backup.json
```

El archivo config.json contiene:

- Versión del esquema de datos.
- Configuración de la aplicación.
- Categorías.
- Tarjetas de carpeta.
- Orden de elementos.
- Favoritos.
- Historia de uso.

### Ejemplo de estructura JSON

```json
{
  "schemaVersion": 1,
  "settings": {
    "theme": "system",
    "language": "en",
    "globalShortcut": "Ctrl+Alt+Space",
    "autostart": false,
    "startMinimized": true,
    "hideAfterOpen": true,
    "hideOnBlur": true,
    "rememberCategory": true,
    "confirmDelete": true,
    "showRecent": false,
    "showFavorites": false,
    "viewMode": "grid",
    "windowWidth": 720,
    "windowMaxHeight": 600,
    "windowPosition": "center",
    "backgroundOpacity": 100,
    "lastCategoryId": null
  },
  "categories": [
    {
      "id": "category-uuid",
      "name": "Разработка",
      "color": "#82A9F3",
      "order": 0
    }
  ],
  "folders": [
    {
      "id": "folder-uuid",
      "name": "Мои проекты",
      "path": "D:\\Projects",
      "categoryId": "category-uuid",
      "icon": "folder",
      "color": "#DCB264",
      "order": 0,
      "favorite": false,
      "createdAt": "2026-01-01T12:00:00Z",
      "updatedAt": "2026-01-01T12:00:00Z",
      "lastOpenedAt": null
    }
  ]
}
```

Utilice UUID para identificadores.

Para tarjetas sin categoría, use categoryId con el valor null.

Las categorías del sistema no se almacenan como las categorías de usuarios normales.

El historial de carpetas recientes se genera en función de lastOpenedAt.

Los datos proporcionados son un ejemplo de la estructura y no el contenido de la configuración cuando se lanzó por primera vez.

### Requisitos para ahorrar

- Guardado automático después de los cambios.
- Escritura de archivos segura atómica o equivalente.
- Protección contra grabación simultánea.
- Una copia de seguridad de la última configuración correcta.
- Validación de datos al cargar.
- Restaurar desde una copia de seguridad si el archivo principal está dañado.
- Soporte para futuras migraciones de esquemas de datos.

No sobrescriba datos de usuario dañados sin crear una copia de seguridad.

---

## 21. Importación y exportación

El usuario puede exportar la configuración a un archivo JSON a través del cuadro de diálogo de guardar del sistema.

La importación se realiza a través del cuadro de diálogo de selección de archivos del sistema.

Antes de importar:

1. Verifique el formato del archivo.
2. Consulte la versión esquemática.
3. Verificar la corrección de la estructura.
4. Cree una copia de seguridad de la configuración actual.
5. Solicitar confirmación de reposición de datos.

Si la importación falla, la configuración actual no debe modificarse.

No es necesario fusionar múltiples configuraciones en la versión 1.0.

---

En Ajustes → Datos, selecciona «Vaciar colección…» y confirma. QuickSpace guarda un JSON completo en la subcarpeta `exports` de la carpeta de configuración antes de borrar las tarjetas y categorías. Si falla la exportación, conserva la colección. Usa «Importar JSON…» para restaurarla.

## 22. Diseño de interfaz

Estilo visual:

- Minimalismo moderno.
- Elementos de diseño fluidos.
- Facilidad visual de Spotlight.
- Tipografía cuidada.
- Jerarquía visual simple.
- Falta de elementos decorativos sin finalidad funcional.

### Requisitos básicos

- Filetes de elementos: 8–12 px.
- Redondeo de la ventana principal: aproximadamente 16 px.
- Sistema de sangría unificado.
- Sombras suaves.
- Paleta de colores neutros.
- Indicar claramente cuándo el puntero está sobre un control.
- Estados de enfoque visibles.
- Animaciones fluidas que duran entre 100 y 180 ms.
- Soporte para la configuración del sistema para reducir animaciones.

### fuente

Utilice la pila del sistema:

```css
font-family: "Segoe UI Variable", "Segoe UI", sans-serif;
```

### Temas de color

Luz:

- Antecedentes: #F7F8FA.
- Tarjetas: #FFFFFF.
- Texto principal: #202124.
- Texto secundario: #6B7280.
- Fronteras: #E5E7EB.
- Acento: #6366F1.

Oscuro:

- Antecedentes: #18181B.
- Tarjetas: #242428.
- Texto principal: #F4F4F5.
- Texto secundario: #A1A1AA.
- Fronteras: #34343A.
- Acento: #818CF8.

Agregue todos los colores, tamaños y rellenos primarios a las Propiedades personalizadas de CSS.

No utilice imágenes ni emojis en lugar de iconos de la interfaz del sistema.

---

## 23. Arquitectura del proyecto

Divida la aplicación en módulos lógicos independientes.

Frontend es responsable de:

- Visualización de la interfaz.
- Formularios.
- Buscar.
- Filtración.
- Navegación.
- Menús contextuales.
- Gestión del estado de la interfaz.

El backend es responsable de:

- Trabajar con el sistema de archivos.
- Abrir carpetas.
- Comprobando los caminos.
- Configuración de lectura y escritura.
- Validación de datos.
- Teclas de acceso rápido globales.
- Bandeja del sistema.
- Inicio automático.
- Gestión de ventanas.

El backend es la fuente del estado guardado confiable.

No cree varios mecanismos independientes para almacenar los mismos datos.

### Estructura del proyecto propuesta

```text
quickspace/
├── src/
│   ├── index.html
│   ├── main.js
│   ├── assets/
│   │   ├── icons/
│   │   └── logo.svg
│   ├── styles/
│   │   ├── variables.css
│   │   ├── reset.css
│   │   ├── base.css
│   │   ├── layout.css
│   │   ├── components.css
│   │   └── themes.css
│   └── js/
│       ├── app.js
│       ├── state.js
│       ├── api.js
│       ├── folders.js
│       ├── categories.js
│       ├── search.js
│       ├── settings.js
│       ├── shortcuts.js
│       ├── context-menu.js
│       ├── drag-drop.js
│       ├── dialogs.js
│       ├── notifications.js
│       └── utils.js
├── src-tauri/
│   ├── capabilities/
│   ├── icons/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands.rs
│   │   ├── config.rs
│   │   ├── models.rs
│   │   ├── folders.rs
│   │   ├── tray.rs
│   │   ├── shortcuts.rs
│   │   └── window.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── tests/
├── docs/
├── package.json
├── vite.config.js
├── README.md
├── CHANGELOG.md
└── .gitignore
```

Se recomienda la estructura. Podrá ajustarse si existe justificación técnica.

No cree módulos vacíos que no se utilicen.

---

## 24. Backend API

Proporciona un conjunto limitado de comandos Tauri escritos.

Comandos de ejemplo:

- get_config
- create_folder
- update_folder
- delete_folder
- reorder_folders
- create_category
- update_category
- delete_category
- reorder_categories
- open_folder
- check_folder_exists
- toggle_favorite
- clear_recent
- update_settings
- import_config
- export_config
- reset_settings
- register_global_shortcut
- show_launcher
- hide_launcher
- quit_app

Los nombres de los comandos se pueden ajustar durante el desarrollo.

Todos los comandos deben devolver un resultado predecible o un error estructurado.

Valide los datos de entrada en el lado de Rust.

No confíe en los datos sólo porque provienen de la interfaz local.

---

## 25. Seguridad

QuickSpace no debería:

- Eliminar carpetas reales.
- Cambie el nombre de las carpetas reales.
- Mover archivos.
- Cambiar el contenido de los archivos de usuario.
- Enviar datos de usuario a Internet.
- Recoger telemetría.
- Ejecute comandos arbitrarios del sistema operativo.
- Solicitar derechos de administrador innecesariamente.

Abra carpetas a través de una API de sistema seguro o un mecanismo Tauri limitado adecuado.

No forme comandos de shell concatenando la entrada del usuario.

No utilices evaluación.

No inserte nombres y rutas personalizados en HTML sin un manejo seguro.

Para las capacidades de Tauri, utilice los permisos mínimos requeridos.

Configurar la política de seguridad de contenido.

No cargue páginas web remotas en la ventana principal de la aplicación.

---

## 26. Rendimiento

La aplicación debe seguir respondiendo cuando hay varios cientos de tarjetas.

Indicadores objetivo:

- Apariencia de un lanzador ya en ejecución: hasta 200 ms.
- Respuesta de búsqueda: hasta 50 ms con 500 tarjetas.
- Sin carga de fondo constante en el procesador.
- No hay bloqueo de operaciones del sistema de archivos en UI.
- No hay retrasos notables al cambiar de categoría.
- Consumo mínimo de RAM teniendo en cuenta WebView2.

Las métricas son objetivos de optimización, no valores garantizados.

Los indicadores reales deben medirse en la etapa de prueba.

---

## 27. Manejo de errores

Prever el manejo de las siguientes situaciones:

- La carpeta no existe.
- El disco está desconectado.
- El recurso de red no está disponible.
- Sin derechos de acceso.
- No se pudo abrir el Explorador de archivos.
- No se pudo guardar la configuración.
- El archivo JSON está dañado.
- Importación incorrecta.
- Conflicto global de teclas de acceso rápido.
- No se pudo habilitar la ejecución automática.
- Error de inicialización de la aplicación.

Para errores no críticos, utilice pequeñas notificaciones dentro de la interfaz.

Para errores críticos, utilice mensajes de diálogo claros.

No muestre excepciones no controladas ni rastros técnicos al usuario en lugar de un mensaje claro.

---

## 28. Primer lanzamiento

Cuando se inicia por primera vez, muestra una interfaz vacía.

Mensaje principal:

"Tus carpetas favoritas están siempre a mano".

Texto adicional:

"Agregue la primera carpeta para acceder rápidamente a ella".

Botón:

"Agregar carpeta".

También muestra información sobre herramientas con una tecla de acceso rápido global.

Sugerimos habilitar la ejecución automática junto con Windows.

No habilite la ejecución automática sin el consentimiento del usuario.

No cree rutas de demostración a carpetas inexistentes.

---

## 29. Montaje y distribución

Preparar:

- Modo de desarrollo.
- Montaje de producción.
- Instalador para Windows x64.
- Icono de aplicación.
- Icono de la bandeja del sistema.
- Instrucciones de instalación.
- Instrucciones de automontaje.

Utilice las capacidades de ensamblaje estándar de Tauri.

El formato de instalación preferido es NSIS EXE.

Considere la presencia de Microsoft Edge WebView2 Runtime.

La aplicación después de la instalación debería funcionar sin Node.js, Rust y el entorno de desarrollo.

No requiere conexión a Internet para un uso normal.

No agregue actualizaciones automáticas en la primera versión.

No trate la solicitud como firmada por un certificado digital si no existe una firma real.

---

## 30. Pruebas

Compruebe los siguientes escenarios:

- Primer lanzamiento.
- Reinicie la aplicación.
- Creando una tarjeta.
- Editando una tarjeta.
- Quitar una tarjeta.
- Crear y eliminar una categoría.
- Arrastra y suelta tarjetas.
- Arrastra una carpeta desde el Explorador.
- Busque por nombre y ruta.
- Abriendo una carpeta local.
- Abriendo una carpeta con cirílico en el camino.
- Abrir una carpeta con espacios en la ruta.
- Trabajar con un disco externo.
- Trabajar con una carpeta de red inaccesible.
- Operación de teclas de acceso rápido globales.
- Conflicto de teclas de acceso rápido.
- Funcionamiento de la bandeja del sistema.
- Inicio automático.
- Oculta una ventana cuando se pierde el foco.
- Funcionamiento del cuadro de diálogo de selección de carpetas del sistema.
- Guardar la configuración después del reinicio.
- Cambiar el tema de la interfaz.
- Importar y exportar.
- Restaurar una configuración dañada.
- Trabaja en múltiples monitores.
- Escalado de Windows 100%, 125%, 150% y 200%.
- Trabajando con 500 tarjetas.
- Instalación y desinstalación de una aplicación.

Agregue pruebas automáticas para modelos de datos, validación, migraciones, guardado de configuración y operaciones básicas de tarjetas.

Los escenarios del sistema que requieren Windows real deben verificarse por separado.

---

## Accesos directos a programas y sitios en la versión 1.1

El formulario Agregar acceso directo acepta la ruta completa al EXE local o una dirección HTTP/HTTPS. El botón "Seleccionar EXE..." abre un cuadro de diálogo del sistema. Cuando hace clic en una tarjeta guardada, QuickSpace inicia el EXE sin argumentos o pasa la dirección al navegador predeterminado. Seleccionar un archivo, guardarlo, verificar su disponibilidad e importarlo no activan por sí solos el objetivo. Los accesos directos admiten edición, categorías, búsqueda, favoritos e historial al igual que las carpetas.

El campo `kind` en el elemento `folders` acepta `folder`, `program` o `website`. La ausencia de un campo indica una carpeta del formato anterior. Para un sitio web, el campo `path` almacena la dirección completa junto con los parámetros y un fragmento.

## 31. Limitaciones de la versión 1.0

No implementar en la primera versión:

- Sincronización en la nube.
- Registro de usuario.
- Lanzar programas arbitrarios.
- Sitios de apertura.
- Abrir archivos individuales.
- Espacios de trabajo de múltiples recursos.
- Categorías anidadas.
- Un completo administrador de archivos.
- Integración en el menú contextual del Explorador.
- Busque en todo el sistema de archivos.
- Complementos.
- Actualización automática.
- Telemetría.
- Inteligencia artificial.

La arquitectura debería permitir que estas características se agreguen más adelante sin tener que reelaborar completamente la aplicación.

---

## 32. Etapas de desarrollo

### Etapa 1. Inicialización

- Crea el proyecto Tauri 2.
- Configure Vite y Vanilla JavaScript.
- Preparar la estructura del proyecto.
- Configura la construcción.
- Verifique el inicio de la aplicación.

### Etapa 2. Integración del sistema

- Crea una ventana emergente.
- Implementar una bandeja del sistema.
- Registre una tecla de acceso rápido global.
- Implementar mostrar y ocultar la ventana.
- Implementar apertura de carpetas.
- Agregue protección contra múltiples instancias.

### Etapa 3. Modelo de datos

- Crea modelos de Rust.
- Implementar almacenamiento JSON.
- Agregar validación.
- Implementar respaldo.
- Preparar un mecanismo de migración.

### Etapa 4. Interfaz principal

- Panel superior.
- Buscar.
- Categorías.
- Cuadrícula de tarjetas.
- Estados vacíos.
- Notificaciones.

### Etapa 5. Gestión de tarjetas

- Adición.
- Edición.
- Borrar.
- Menú contextual.
- Seleccione iconos y colores.
- Arrastra y suelta.

### Etapa 6. Funciones adicionales

- Favoritos.
- Reciente.
- Modos de visualización.
- Comprobando la disponibilidad de carpetas.
- Navegación por teclado.

### Etapa 7. Configuración

- Temas de la interfaz.
- Inicio automático.
- Comportamiento de la ventana.
- Teclas de acceso rápido.
- Importar y exportar.

### Etapa 8. Finalización

- Pruebas.
- Corrección de errores.
- Mejoramiento.
- Documentación.
- Montaje del instalador.

Cada etapa debe terminar en un estado de funcionamiento del proyecto.

---

## 33. Criterios de preparación

QuickSpace 1.0 se considera listo si:

- La aplicación está instalada en Windows 11.
- La aplicación se ejecuta sin un entorno de desarrollo.
- El lanzador se llama mediante la tecla de acceso rápido global.
- La bandeja del sistema funciona correctamente.
- Las tarjetas se crean, editan y eliminan.
- Las categorías funcionan correctamente.
- Las carpetas se abren en el Explorador estándar.
- La búsqueda funciona sin retrasos notables.
- La configuración se guarda entre ejecuciones.
- La ejecución automática funciona después de que el usuario la activa.
- La importación y exportación funcionan correctamente.
- Las carpetas inaccesibles no provocan bloqueos.
- La aplicación funciona sin Internet.
- Los archivos y carpetas reales del usuario no se modifican.
- No se conocen errores críticos.
- Documentación e instalador preparados.

---

## 34. Instrucciones del Códice

Eres un desarrollador experimentado de aplicaciones de escritorio que se especializa en Tauri 2, Rust, JavaScript y Windows.

Es necesario desarrollar la aplicación QuickSpace de acuerdo con esta especificación técnica.

Antes de la implementación:

1. Estudie los términos de referencia en su totalidad.
2. Verifique el contenido del proyecto existente.
3. Verifique las herramientas y dependencias instaladas.
4. Identificar posibles limitaciones técnicas.
5. Preparar un plan de implementación coherente.
6. Registre las decisiones arquitectónicas en la documentación.

Durante el desarrollo:

- Cíñete a los principios de KISS, DRY y YAGNI.
- Utilice una arquitectura modular simple.
- No compliques tu código innecesariamente.
- No agregue funcionalidad que no esté en las especificaciones técnicas.
- Utilice nombres claros para variables y funciones.
- Compartir la responsabilidad de los módulos.
- Verifique la compatibilidad de dependencias.
- Utilice la documentación oficial de Tauri 2.
- No utilice API Tauri 1 obsoletas.
- No reemplace la funcionalidad funcional con talones.
- No oculte errores de compilación y prueba.
- No cambie los archivos de usuario existentes a menos que sea necesario.
- No lleves a cabo órdenes destructivas.
- Después de cada etapa, ejecute las comprobaciones disponibles.
- Actualizar la documentación a medida que avanza el desarrollo.

Cree los siguientes documentos:

- [README.md](../docs/readme/README.es.md) - descripción, instalación, lanzamiento y montaje.
- [CHANGELOG.md](CHANGELOG.es.md) — historial de cambios.
- [docs/SPEC.md](../docs/translations/SPEC.es.md)—especificación técnica.
- [docs/ARCHITECTURE.md](../docs/translations/ARCHITECTURE.es.md)—arquitectura de la aplicación.
- [docs/ROADMAP.md](../docs/translations/ROADMAP.es.md) — etapas de desarrollo.
- [docs/TESTING.md](../docs/translations/TESTING.es.md) — escenarios de prueba y resultados.
- [AGENTS.md](AGENTS.es.md) — instrucciones permanentes para agentes codificadores.

Si el requisito no puede implementarse por el medio elegido, describa el motivo y ofrezca una alternativa. No cambie los requisitos esenciales sin aprobación.

No afirme que las pruebas o compilaciones fueron exitosas si en realidad no se ejecutaron.

Empiece por analizar los términos de referencia y preparar un plan. Luego proceda a la implementación de la primera etapa.
