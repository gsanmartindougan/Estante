# Informe funcional para la landing de Estante

## Resumen del producto

Estante es una biblioteca y lanzador de escritorio para Linux. Reúne juegos que ya están instalados en distintos launchers, accesos a programas locales y juegos de Windows configurados con UMU. Desde una sola pantalla permite encontrar un juego, revisar su arte y metadatos, organizarlo y abrirlo con su plataforma de origen.

- **Versión documentada:** 0.6.0
- **Plataforma:** Linux
- **Enfoque de la landing:** biblioteca visual, organización flexible y configuración de lanzamiento.

## Funciones

### 1. Biblioteca de varios launchers

Estante importa los juegos disponibles en Steam, Heroic, Faugus y RecompLauncher. Los juegos importados conservan su origen y se lanzan con el launcher correspondiente. La sección de importación permite actualizar cada fuente, importar todos los launchers y restaurar juegos excluidos.

La aplicación también permite añadir accesos locales a ejecutables y scripts. Es útil para juegos instalados fuera de las tiendas integradas y para programas que se quieran iniciar desde la biblioteca.

### 2. Alta de juegos locales y Windows

Para un juego local se puede guardar el título, la ruta del ejecutable, argumentos, directorio de trabajo y categorías. Se admiten ejecutables Linux como scripts `.sh` y AppImage.

Para juegos Windows, el alta usa UMU Launcher: se indica el archivo `.exe`, los argumentos, el directorio de trabajo, Proton y la carpeta de prefijo. Estante no convierte los juegos importados de otros launchers en entradas UMU; la configuración UMU aplica a los juegos añadidos manualmente como juegos Windows.

### 3. Organización y búsqueda

- Búsqueda por título desde la biblioteca.
- Filtro por categoría.
- Creación, renombrado, eliminación y reordenación de categorías.
- Selección de una categoría predeterminada.
- Asignación de varias categorías a un juego.
- Navegación alfabética y paginación para recorrer colecciones grandes.
- Edición de los datos de cada juego.

La captura de Categorías muestra el selector de categoría, el orden y la lista de juegos asociados.

### 4. Vistas y navegación

La biblioteca tiene dos modos: Lista y Cuadrícula. En Lista, la rueda de juegos puede colocarse arriba, abajo, a la izquierda o a la derecha; las capturas muestran esas cuatro posiciones con carátulas y fondos reales. La cuadrícula presenta varias carátulas y mantiene a la vista la información del juego seleccionado.

Lista incluye controles propios para la posición de la rueda, el arte, el fondo, el hero, la presentación y la información del juego. Carrusel y PS5/Sense no son modos independientes en la versión actual y no se presentan como tales en la galería.

La navegación funciona con teclado y mando. La interfaz incluye indicaciones de los botones del mando y búsqueda en pantalla para jugar desde el sofá.

### 5. Carátulas, fondos y metadatos

Cada juego puede tener arte separado para estos campos:

- Carátula vertical.
- Carátula cuadrada.
- Logotipo.
- Fondo principal.
- Fondo secundario.

El buscador de arte ofrece SteamGridDB, capturas de Steam y Wallhaven para fondos. Para metadatos y resultados de juego se puede recurrir a IGDB, Wikidata y Steam. También permite escoger archivos locales. El scraping de biblioteca permite marcar qué campos se quieren actualizar y si se reemplaza arte ya guardado.

Las opciones de presentación incluyen atenuación, desenfoque y posición del fondo, además de preferencias para carátulas verticales o cuadradas.

### 6. Ajustes por juego y lanzamiento

En los juegos compatibles se pueden configurar argumentos y directorio de trabajo, además de comandos o scripts previos y posteriores al lanzamiento. Hay opciones para activar MangoHud, GameMode y el driver de Wayland.

Las herramientas de prefijo ofrecen Winetricks, Winecfg y la ejecución de otro programa dentro del prefijo seleccionado.

### 7. UMU, Proton y prefijos

UMU se integra como lanzador para los juegos Windows añadidos manualmente. Estante detecta las versiones de Proton disponibles en el sistema y en instalaciones de Steam; también se puede elegir el Proton predeterminado de UMU.

Los ajustes permiten elegir la versión predeterminada para nuevos juegos y definir varios perfiles de prefijo reutilizables. Cada juego conserva su ruta WINEPREFIX individual; UMU crea allí la estructura del prefijo cuando se inicia por primera vez. Las herramientas de prefijo usan la misma configuración del juego.

**Dependencia:** UMU Launcher se instala por separado. Estante no lo empaqueta ni descarga Proton por cuenta propia.

### 8. Actividad e inicio reciente

La ficha de un juego puede mostrar tiempo jugado, número de sesiones y última vez que se abrió. La biblioteca también puede mostrar un widget con el último juego usado. Los elementos de hora, fecha y batería dependen de la configuración y del dispositivo.

### 9. Apariencia y salvapantallas

Los ajustes incluyen temas de color con vista previa, preferencias distintas por presentación y un salvapantallas configurable para periodos de inactividad. El fondo puede tomar el arte asociado al juego y respetar sus opciones de posición y tratamiento visual.

## Límites que conviene explicar en la landing

- Estante administra una biblioteca de juegos instalados; no es una tienda y no descarga juegos.
- Los launchers integrados deben estar instalados y tener sus juegos disponibles.
- UMU Launcher es una dependencia externa para ejecutar juegos Windows añadidos manualmente.
- Algunas búsquedas de metadatos o arte dependen de credenciales del proveedor, como SteamGridDB o IGDB.
- Los juegos añadidos manualmente y los importados desde otros launchers tienen flujos de configuración diferentes.

## Texto sugerido para la landing

- **Titular:** Todos tus juegos. Un solo lugar.
- **Descripción:** Reúne tus bibliotecas de Steam, Heroic, Faugus y RecompLauncher. Organiza los juegos con categorías, carátulas y fondos; lánzalos con su plataforma de origen o configura juegos Windows con UMU y Proton.
- **Llamada a la acción:** Descargar Estante para Linux.

## Capturas reales en inglés

Las capturas siguientes son del ejecutable compilado de Estante en inglés, con juegos y arte reales de una biblioteca en uso. La galería de la landing muestra los modos Lista y Cuadrícula, cuatro posiciones de la rueda en Lista y varias opciones de apariencia.

- [Lista — rueda abajo](public/galeria/list-bottom.png)
- [Lista — rueda a la izquierda](public/galeria/list-left.png)
- [Lista — rueda a la derecha](public/galeria/list-right.png)
- [Lista — rueda arriba](public/galeria/list-top.png)
- [Ajustes de Lista](public/galeria/list-settings.png)
- [Posición de la rueda](public/galeria/list-position.png)
- [Posición del hero](public/galeria/list-hero-position.png)
- [Cuadrícula](public/galeria/grid.png)
- [Gestión de categorías](public/estante-categorias.png)
- [Importación y scraping](public/estante-importacion.png)
- [UMU y Proton predeterminado](public/estante-umu.png)

### Nota interna de producción (no publicar)

Las capturas Grid, Categorías, Scraping y UMU se tomaron desde una copia temporal de la biblioteca real; en esa copia se cambió el idioma y se desactivó el autoarranque/cierre de launchers. Las capturas de las vistas y Lista usaron esa misma biblioteca. No edité manualmente los archivos originales. La captura UMU oculta las rutas locales mediante un recorte.
