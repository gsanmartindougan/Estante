# Backend manual: búsqueda de fondos

Este manual cubre únicamente el flujo de búsqueda y descarga de imágenes de
proveedores en la aplicación Rust/Slint. No es un inventario de todo el backend
ni de los lanzadores.

## Wallhaven

La búsqueda de Wallhaven se inicia desde el editor de fondos y reutiliza
`ArtworkOption`, el flujo cancelable y la descarga de artwork existentes. La
consulta pública usa resultados SFW, la categoría General, proporción 16:9 y
resolución mínima 1920×1080. La API pública permite esta búsqueda sin clave; la
documentación de proveedor está en [Wallhaven API v1](https://www.whvn.cc/help/api).
La paginación sigue `meta.current_page` y `meta.last_page`; «Cargar más» aparece
solo si quedan páginas y añade sus imágenes al listado actual conservando la
posición del desplazamiento.

El adaptador convierte cada resultado válido en una opción con su imagen
original y miniatura. Antes de mostrar o guardar una imagen, `artwork_bytes`
comprueba el identificador, restringe las URLs a `w.wallhaven.cc` y
`th.wallhaven.cc` sobre HTTPS, y verifica que los bytes sean una imagen válida.
La descarga final sigue usando el directorio de caché compartido.

## Recorrido del proveedor

- `rust/src/artwork.rs`: consulta HTTP, conversión de respuesta y validación de
  hosts/imagen; `preview` usa la miniatura y `download` guarda la imagen
  original.
- `rust/src/slint_ui/window/artwork_callbacks.rs`: búsqueda cancelable en hilo
  de trabajo, acumulación de páginas y selección/descarga desde la interfaz.
- `rust/ui/list.slint`: opción Wallhaven, disponible al elegir Fondo o Fondo
  secundario, y control «Cargar más» cuando quedan resultados.

Las solicitudes y errores siguen las pautas de
[`backend-guidelines.md`](backend-guidelines.md). La UI propaga los errores del
proveedor por el mecanismo existente.
