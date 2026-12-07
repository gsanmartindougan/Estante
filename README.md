# Estante

Estante organiza una biblioteca de juegos de Steam, Faugus, Heroic y accesos
locales. La aplicación principal está hecha con Rust y Slint; Qt ya no forma
parte de este proyecto.

## Funciones

- Vistas **Lista** y **Grid**, manejables con teclado o mando.
- Importación, búsqueda, categorías y edición de juegos.
- Fondos, covers y logos por juego, con ajustes de presentación.
- Historial de sesiones, protector de pantalla y barra con hora, fecha y batería
  cuando el dispositivo la expone.
- Lanzamiento de juegos Windows añadidos manualmente con UMU Launcher, Proton y
  perfiles de prefijo configurables.

### Juegos Windows con UMU Launcher

Los juegos Windows añadidos manualmente se ejecutan con `umu-run` de UMU Launcher.
Elige una versión de Proton instalada o deja que UMU Launcher use su Proton
predeterminado (no se configura `PROTONPATH`).
Estante busca versiones en las bibliotecas de Steam y en rutas de sistema como
`/usr/share/steam/compatibilitytools.d`, donde CachyOS instala Proton-CachyOS.
Se pueden crear varios perfiles de prefijo con nombre y elegir uno como
predeterminado. Cambiar el predeterminado no reasigna el perfil que ya tenga
asignado cada juego. Cada juego manual tiene además su propia ruta `WINEPREFIX`,
que se sugiere bajo la carpeta del perfil usando el nombre del juego y se puede
editar o elegir con el explorador integrado. UMU crea la estructura del prefijo
en esa ruta al primer lanzamiento.

Los juegos importados de Steam, Faugus, Heroic y Recomp conservan su lanzador
actual. UMU Launcher es una dependencia externa: consulta la
[guía oficial de instalación](https://github.com/Open-Wine-Components/umu-launcher#installing)
y el [repositorio oficial](https://github.com/Open-Wine-Components/umu-launcher).
Estante no instala UMU Launcher automáticamente.

Los formatos de biblioteca y ajustes existentes siguen en
`$XDG_DATA_HOME/estante` (normalmente `~/.local/share/estante`).

## Capturas y vídeos de la aplicación

Estas son capturas de la compilación Release actual con juegos de la biblioteca real. Las vistas principales están en español; los paneles de ajustes que se indican como tales están en inglés.

### Vistas de la biblioteca

| Grid | Lista |
|:---:|:---:|
| ![Vista Grid de Estante](brand/es/exports/04-producto.png) | ![Vista Lista de Estante](brand/originals/estante-list-default.png) |

### Posiciones de la rueda en Lista

| Arriba | Izquierda | Derecha | Abajo |
|:---:|:---:|:---:|:---:|
| ![Rueda arriba](brand/promo/media/es/carousel.png) | ![Rueda a la izquierda](brand/promo/media/es/controls.png) | ![Rueda a la derecha](brand/promo/media/es/keyboard.png) | ![Rueda abajo](brand/promo/media/es/playing.png) |

### Ajustes de la aplicación

Las capturas de ajustes están en inglés, tal como se muestran en la galería.

| Lista | Fondo y hero | Categorías | Importación |
|:---:|:---:|:---:|:---:|
| ![Ajustes de Lista](brand/promo/media/en/appearance.png) | ![Ajustes de fondo](brand/promo/media/en/background.png) | ![Gestión de categorías](brand/promo/media/en/categories.png) | ![Importación y scraping](brand/promo/media/en/imports.png) |

### Vídeos promocionales

Cada vídeo dura 20 segundos e incluye subtítulos integrados. Son montajes de capturas reales de la aplicación, no grabaciones de interacciones. Pulsa una miniatura para abrir el MP4.

| Español | English |
|:---:|:---:|
| [![Vídeo en español: dos modos](brand/promo/es/horizontal/04-apariencias.jpg)](brand/promo/es/horizontal/04-apariencias.mp4) | [![Video in English: two views](brand/promo/en/horizontal/04-apariencias.jpg)](brand/promo/en/horizontal/04-apariencias.mp4) |

<details>
<summary>Ver los 40 vídeos: 10 temas, dos idiomas y dos formatos</summary>

| Tema | ES · horizontal | ES · vertical | EN · horizontal | EN · vertical |
|---|---|---|---|---|
| Presentación | [MP4](brand/promo/es/horizontal/01-estante.mp4) | [MP4](brand/promo/es/vertical/01-estante.mp4) | [MP4](brand/promo/en/horizontal/01-estante.mp4) | [MP4](brand/promo/en/vertical/01-estante.mp4) |
| Reúne tus juegos | [MP4](brand/promo/es/horizontal/02-biblioteca.mp4) | [MP4](brand/promo/es/vertical/02-biblioteca.mp4) | [MP4](brand/promo/en/horizontal/02-biblioteca.mp4) | [MP4](brand/promo/en/vertical/02-biblioteca.mp4) |
| Organización | [MP4](brand/promo/es/horizontal/03-organiza.mp4) | [MP4](brand/promo/es/vertical/03-organiza.mp4) | [MP4](brand/promo/en/horizontal/03-organiza.mp4) | [MP4](brand/promo/en/vertical/03-organiza.mp4) |
| Dos modos para explorar | [MP4](brand/promo/es/horizontal/04-apariencias.mp4) | [MP4](brand/promo/es/vertical/04-apariencias.mp4) | [MP4](brand/promo/en/horizontal/04-apariencias.mp4) | [MP4](brand/promo/en/vertical/04-apariencias.mp4) |
| Personalización | [MP4](brand/promo/es/horizontal/05-personaliza.mp4) | [MP4](brand/promo/es/vertical/05-personaliza.mp4) | [MP4](brand/promo/en/horizontal/05-personaliza.mp4) | [MP4](brand/promo/en/vertical/05-personaliza.mp4) |
| Controles | [MP4](brand/promo/es/horizontal/06-controles.mp4) | [MP4](brand/promo/es/vertical/06-controles.mp4) | [MP4](brand/promo/en/horizontal/06-controles.mp4) | [MP4](brand/promo/en/vertical/06-controles.mp4) |
| Actividad | [MP4](brand/promo/es/horizontal/07-actividad.mp4) | [MP4](brand/promo/es/vertical/07-actividad.mp4) | [MP4](brand/promo/en/horizontal/07-actividad.mp4) | [MP4](brand/promo/en/vertical/07-actividad.mp4) |
| Durante y entre partidas | [MP4](brand/promo/es/horizontal/08-mientras-juegas.mp4) | [MP4](brand/promo/es/vertical/08-mientras-juegas.mp4) | [MP4](brand/promo/en/horizontal/08-mientras-juegas.mp4) | [MP4](brand/promo/en/vertical/08-mientras-juegas.mp4) |
| Instalación y actualizaciones | [MP4](brand/promo/es/horizontal/09-instala-actualiza.mp4) | [MP4](brand/promo/es/vertical/09-instala-actualiza.mp4) | [MP4](brand/promo/en/horizontal/09-instala-actualiza.mp4) | [MP4](brand/promo/en/vertical/09-instala-actualiza.mp4) |
| Arte y fichas de juego | [MP4](brand/promo/es/horizontal/10-imagenes-fichas.mp4) | [MP4](brand/promo/es/vertical/10-imagenes-fichas.mp4) | [MP4](brand/promo/en/horizontal/10-imagenes-fichas.mp4) | [MP4](brand/promo/en/vertical/10-imagenes-fichas.mp4) |

</details>

## Ejecutar e instalar

Desde el código fuente:

```sh
./run.sh
```

Para instalar el binario nativo en `~/.local`:

```sh
./install.sh
```

El AppImage x86_64 está en [GitHub Releases](https://github.com/gsanmartindougan/Estante/releases).
Faugus se instala por separado para iniciar sus juegos.

## Compilar y empaquetar

```sh
cargo build --offline --release --manifest-path rust/Cargo.toml
python3 packaging/build-release.py
python3 packaging/build-appimage.py --appdir-only
```

El empaquetado completo del AppImage necesita además appimage-builder. Python se
usa en los instaladores y empaquetadores, y en herramientas opcionales para
generar materiales de marca. La aplicación instalada y su ejecución diaria no
dependen de Python.

## Proyecto Qt legacy

El frontend Qt se ha separado en el proyecto hermano `estante-qt-legacy`.
Conserva sus fuentes, dependencias, instalador y documentación; no se incluye en
el binario ni en el archivo fuente de Estante principal.
