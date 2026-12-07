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

Los 40 clips se pueden reproducir directamente aquí con los controles de GitHub. Cada vídeo dura 20 segundos e incluye subtítulos integrados; son montajes de capturas reales de la aplicación. Los MP4 originales siguen disponibles en `brand/promo/` para descargarlos.

<details>
<summary>Ver los 40 vídeos: 10 temas, dos idiomas y dos formatos</summary>

<details>
<summary>Presentación</summary>

**ES · horizontal**

https://github.com/user-attachments/assets/08efc21d-5e06-436a-9f4a-cf547204cd92

**ES · vertical**

https://github.com/user-attachments/assets/79c13e40-a21c-4987-935a-7da1ff8093e4

**EN · horizontal**

https://github.com/user-attachments/assets/dc051d5f-1322-459c-9148-aae5048c967b

**EN · vertical**

https://github.com/user-attachments/assets/62c7f765-a002-484c-bf0c-800be37ccea7

</details>

<details>
<summary>Reúne tus juegos</summary>

**ES · horizontal**

https://github.com/user-attachments/assets/bc794337-b62f-4bd2-b691-c55cf5d84d4c

**ES · vertical**

https://github.com/user-attachments/assets/e718953d-b331-44e8-b1cf-e3df3426abf8

**EN · horizontal**

https://github.com/user-attachments/assets/d21b63cb-d2f5-447d-a745-40b9818f4688

**EN · vertical**

https://github.com/user-attachments/assets/353e82fe-b003-4e26-927d-ea391e015cff

</details>

<details>
<summary>Organización</summary>

**ES · horizontal**

https://github.com/user-attachments/assets/4042ec77-4bbd-40c3-a8f3-c9a7f512f625

**ES · vertical**

https://github.com/user-attachments/assets/15a406c7-35c2-4440-b103-6707160f8480

**EN · horizontal**

https://github.com/user-attachments/assets/aea65c7a-5b6e-4685-b403-5c314e575d71

**EN · vertical**

https://github.com/user-attachments/assets/90fd44a0-f20b-4f8d-8bc4-29911c652abb

</details>

<details>
<summary>Dos modos para explorar</summary>

**ES · horizontal**

https://github.com/user-attachments/assets/c72c520b-4392-46b2-85a5-7b322c93a0c8

**ES · vertical**

https://github.com/user-attachments/assets/856cd295-c156-4687-8ce3-2d096e4242dc

**EN · horizontal**

https://github.com/user-attachments/assets/f293207f-92d4-488f-bc6a-e6f87c3d1afb

**EN · vertical**

https://github.com/user-attachments/assets/5244a492-8392-4dd2-bae5-e005d00a3645

</details>

<details>
<summary>Personalización</summary>

**ES · horizontal**

https://github.com/user-attachments/assets/93481c2e-6800-4793-9176-bced653f4b0e

**ES · vertical**

https://github.com/user-attachments/assets/69af3037-6930-44bf-b11a-21d56528207e

**EN · horizontal**

https://github.com/user-attachments/assets/4add55bd-2916-424a-a3a9-563c06222c65

**EN · vertical**

https://github.com/user-attachments/assets/d32378dc-dab6-48ae-a159-a6cab08c9b88

</details>

<details>
<summary>Controles</summary>

**ES · horizontal**

https://github.com/user-attachments/assets/7d0db80b-1a10-422e-a97c-d2a5588bb4f8

**ES · vertical**

https://github.com/user-attachments/assets/4071e7fd-bf78-4dfc-95b3-2c55e2d78a8c

**EN · horizontal**

https://github.com/user-attachments/assets/3f8ce2ae-7bbe-4d8f-8146-4727e7037ca6

**EN · vertical**

https://github.com/user-attachments/assets/c5ba542c-6618-4b68-9053-f350108dcd1a

</details>

<details>
<summary>Actividad</summary>

**ES · horizontal**

https://github.com/user-attachments/assets/e93d80b2-b78c-43f8-98f8-ceca9b29a344

**ES · vertical**

https://github.com/user-attachments/assets/b5923da7-5c62-4164-9375-05f3c49b2d9e

**EN · horizontal**

https://github.com/user-attachments/assets/35bf4e73-1c98-4f12-929a-033e4be7f145

**EN · vertical**

https://github.com/user-attachments/assets/2fe05d70-da55-498e-8707-8680f3c48693

</details>

<details>
<summary>Durante y entre partidas</summary>

**ES · horizontal**

https://github.com/user-attachments/assets/6650d6e4-22ad-4abd-a858-5a32e86e8a45

**ES · vertical**

https://github.com/user-attachments/assets/4a482d2f-f174-427d-8ae8-e6d03b61b4eb

**EN · horizontal**

https://github.com/user-attachments/assets/d83d7531-f276-4cd1-96da-7a163cfc1f1e

**EN · vertical**

https://github.com/user-attachments/assets/0f9d71c1-a564-43e0-99e3-e52ff1ccb598

</details>

<details>
<summary>Instalación y actualizaciones</summary>

**ES · horizontal**

https://github.com/user-attachments/assets/6177cba2-f8cd-48f0-9ef6-536ee14c6457

**ES · vertical**

https://github.com/user-attachments/assets/674a1547-1e81-4ebb-927e-b30e32b9fc3c

**EN · horizontal**

https://github.com/user-attachments/assets/7ebf58ea-685c-480d-a11e-84e7522f1b69

**EN · vertical**

https://github.com/user-attachments/assets/60cac83e-0ed7-4e55-9108-cde615562ae2

</details>

<details>
<summary>Arte y fichas de juego</summary>

**ES · horizontal**

https://github.com/user-attachments/assets/47fda6cb-811f-45c7-9614-a22bcd7e2b8c

**ES · vertical**

https://github.com/user-attachments/assets/6936ba02-4320-4dca-bd4f-06161b6ed056

**EN · horizontal**

https://github.com/user-attachments/assets/a9bdac00-599d-43b7-a560-eeeec94c6618

**EN · vertical**

https://github.com/user-attachments/assets/51e3608b-30ae-424e-a246-9184d358672d

</details>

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
