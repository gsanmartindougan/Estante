# Estante · Medios promocionales

Actualizados el 7 de diciembre de 2026 desde la compilación Release actual.

## Galería de vídeos

El paquete contiene 40 vídeos MP4 sin audio: 10 temas en español e inglés, cada uno en horizontal (1920 × 1080) y vertical (1080 × 1920). Duran 20 segundos, usan H.264 a 24 fps e incluyen subtítulos integrados y archivos UTF-8 SRT/ASS.

Las imágenes de la aplicación se capturaron desde la compilación Release actual de Rust/Slint, con una copia temporal de la biblioteca real del usuario. No se usan maquetas ni diseños de FigCraft como capturas de la aplicación. Las pantallas principales de Lista y Grid usan su idioma correspondiente; algunas pantallas de ajustes reutilizadas de la galería actual siguen en inglés también en los vídeos con subtítulos españoles. No se inicia ningún juego ni se ejecutan importaciones, descargas o compras.

Los archivos originales de `media/es/` y `media/en/` son capturas reales de la ventana completa y vídeos fijos de seis segundos creados a partir de esas imágenes. No graban interacciones con ratón o teclado. Los vídeos finales alternan cuatro capturas de la aplicación, con tarjetas de apertura/cierre y subtítulos. Muestran los modos actuales Lista y Grid; la rueda de Lista se puede colocar arriba, abajo, a la izquierda o a la derecha. Carousel y Sense ya no son modos independientes.

## Archivos

- `media/<idioma>/`: PNG de las capturas fuente, vídeos fijos de seis segundos, notas y `recording.json`.
- `<idioma>/<formato>/`: 40 vídeos finales, subtítulos SRT/ASS, JPG de portada y manifiesto JSON por vídeo.
- `projects/<idioma>/<formato>/`: masters `-base.mp4` limpios y proyectos FilmCraft `.fcproj` con subtítulos editables.
- `qa/`: fotogramas de muestra de los vídeos regenerados.
- `../originals/estante-list-default*.png`: capturas reales actualizadas de Lista.
- `../../landing/estante-landing/public/`: capturas actualizadas de Lista/Grid usadas por la galería en inglés.
- `../sources/promo_plan.py`: textos bilingües y orden de escenas.
- `../sources/render_promos.py`: composición, codificación, comprobaciones y sincronización de subtítulos en los proyectos.

## Regeneración y comprobación

Desde la raíz del repositorio, ejecuta `python3 brand/sources/render_promos.py --workers 2`. Requiere FFmpeg, Pillow y las fuentes Noto Sans Regular/Bold. Si está disponible FilmCraft CLI, el renderer también regenera los proyectos nativos; si no, actualiza los subtítulos y el tamaño de medios de los proyectos existentes y conserva las rutas relativas de los masters.

El renderer decodifica por completo cada MP4 final y comprueba duración, dimensiones, frecuencia de imagen y ausencia de audio. El master limpio permanece junto a cada `.fcproj`. El paquete no certifica el cumplimiento de requisitos de una plataforma concreta y no se ha publicado.
