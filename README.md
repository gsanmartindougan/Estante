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
