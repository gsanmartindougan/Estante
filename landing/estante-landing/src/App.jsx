const features = [
  ['Una biblioteca unificada', 'Importa juegos instalados de Steam, Heroic, Faugus y RecompLauncher. Añade también accesos locales y conserva el launcher de origen para abrir cada juego.'],
  ['Encuentra y organiza', 'Busca por título, filtra por categoría, ordena las categorías y elige una predeterminada. La navegación por letra y las páginas ayudan con bibliotecas grandes.'],
  ['Dos modos de biblioteca', 'Elige Lista o Cuadrícula. En Lista, mueve la rueda de juegos arriba, abajo o a cualquiera de los lados; ajusta el fondo, el foco y la información visible.'],
  ['Carátulas y metadatos', 'Busca carátulas verticales o cuadradas, logos, fondos e información del juego. Puedes elegir arte de SteamGridDB, Steam, Wallhaven, IGDB y Wikidata.'],
  ['Teclado o mando', 'Navega por la biblioteca y ejecuta juegos con teclado o mando. Los controles en pantalla muestran las acciones disponibles para el mando.'],
  ['Ajustes por juego', 'Configura argumentos, directorio de trabajo, scripts antes y después del lanzamiento, MangoHud, GameMode y el driver de Wayland.'],
  ['Juegos de Windows con UMU', 'Elige una versión de Proton detectada o el Proton predeterminado de UMU. Asigna perfiles de prefijo y una carpeta WINEPREFIX independiente a cada juego.'],
  ['Herramientas del prefijo', 'Abre Winetricks, Winecfg o ejecuta otro programa dentro del prefijo configurado. UMU Launcher se instala por separado.'],
  ['Tu actividad', 'Consulta tiempo jugado, número de sesiones y última partida. Activa el widget de juego reciente y configura hora, fecha y batería cuando el dispositivo la ofrece.'],
  ['Pantalla en reposo y temas', 'Configura el salvapantallas y personaliza el aspecto con temas de color y ajustes de presentación.'],
]

const gallery = [
  ['List · wheel at bottom', 'The selected cover sits in the center of the wheel.', '/galeria/list-bottom.png'],
  ['List · wheel at left', 'Move the game wheel to the left side of the screen.', '/galeria/list-left.png'],
  ['List · wheel at right', 'Keep the game details and artwork on the opposite side.', '/galeria/list-right.png'],
  ['List · wheel at top', 'Place the cover wheel above the game artwork.', '/galeria/list-top.png'],
  ['List appearance settings', 'Adjust list position, background, hero and artwork.', '/galeria/list-settings.png'],
  ['List position options', 'Choose left, right, top or bottom for the wheel.', '/galeria/list-position.png'],
  ['List hero position', 'Choose how the game hero sits over its background.', '/galeria/list-hero-position.png'],
  ['Grid', 'Browse covers with the selected game details beside them.', '/galeria/grid.png'],
]

export default function App() {
  return (
    <div className="min-h-screen bg-[#111512] text-[#f2f1e9]">
      <header className="mx-auto flex max-w-6xl items-center justify-between px-6 py-6 lg:px-10">
        <a href="#home" className="flex items-center gap-3 text-xl font-semibold tracking-tight"><img src="/estante-icon-original.svg" alt="" className="h-9 w-9" /> estante</a>
        <nav className="flex items-center gap-7 text-sm text-[#b8beb5]"><a href="#library" className="hover:text-white">La biblioteca</a><a href="#gallery" className="hover:text-white">Galería</a><a href="#features" className="hover:text-white">Funciones</a><a href="#download" className="rounded-full bg-[#d6e5bb] px-5 py-3 font-semibold text-[#172018] transition hover:bg-white">Ver en GitHub <span aria-hidden="true">↗</span></a></nav>
      </header>
      <main id="home">
        <section className="mx-auto grid max-w-6xl items-center gap-14 px-6 pb-24 pt-12 lg:grid-cols-[1fr_0.95fr] lg:px-10 lg:pb-32 lg:pt-20">
          <div>
            <h1 className="max-w-[660px] font-serif text-6xl leading-[0.98] tracking-[-0.04em] sm:text-7xl lg:text-[82px]">Todos tus juegos. Un solo lugar.</h1>
            <p className="mt-7 max-w-lg text-lg leading-8 text-[#aeb6ac]">Estante reúne tus juegos de Steam, Heroic, Faugus y RecompLauncher en una app de escritorio para Linux. Añade juegos locales y lánzalos con su plataforma o con UMU.</p>
            <a id="download" href="https://github.com/gsanmartindougan/Estante/releases" className="mt-9 inline-flex items-center gap-3 rounded-full bg-[#d6e5bb] px-6 py-4 font-semibold text-[#172018] transition hover:bg-white">Descargar para Linux <span aria-hidden="true">↗</span></a>
            <p className="mt-5 text-sm text-[#899389]">Navega con teclado o mando · Lista y Cuadrícula · Rueda configurable</p>
          </div>
          <div id="library" className="space-y-5">
            <figure className="overflow-hidden rounded-2xl border border-[#39443b] bg-[#1b211c] shadow-2xl shadow-black/30"><img src="/estante-grid.png" alt="Captura real de la biblioteca de Estante en vista Cuadrícula" className="block w-full"/><figcaption className="px-4 py-3 text-sm text-[#b8beb5]">Cuadrícula · carátulas, categorías e información del juego</figcaption></figure>
            <div className="grid grid-cols-2 gap-4"><figure className="overflow-hidden rounded-xl border border-[#39443b] bg-[#1b211c]"><img src="/estante-lista.png" alt="Captura real de la vista Lista con una rueda de juegos" className="block w-full"/><figcaption className="px-3 py-2 text-xs text-[#b8beb5]">Lista · selección en rueda y fondo del juego</figcaption></figure><figure className="overflow-hidden rounded-xl border border-[#39443b] bg-[#1b211c]"><img src="/estante-umu.png" alt="Captura real del ajuste de Proton predeterminado para UMU" className="block w-full"/><figcaption className="px-3 py-2 text-xs text-[#b8beb5]">UMU · Proton predeterminado</figcaption></figure></div>
          </div>
        </section>
        <section id="gallery" className="border-t border-[#303a31] bg-[#111512]">
          <div className="mx-auto max-w-6xl px-6 py-20 lg:px-10 lg:py-24">
            <div className="max-w-3xl">
              <h2 className="font-serif text-4xl leading-tight sm:text-5xl">Galería de la aplicación</h2>
              <p className="mt-5 text-base leading-7 text-[#aeb6ac]">Capturas de la interfaz real en inglés, con juegos y carátulas de una biblioteca en uso. La galería enseña las dos vistas disponibles y las posiciones y opciones de apariencia de Lista.</p>
            </div>
            <div className="mt-10 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
              {gallery.map(([title, description, image]) => (
                <figure key={title} className="overflow-hidden rounded-xl border border-[#39443b] bg-[#1b211c]">
                  <a href={image} target="_blank" rel="noreferrer" aria-label={title}>
                    <img src={image} alt={title} className="block aspect-video w-full object-cover" />
                  </a>
                  <figcaption className="px-4 py-3">
                    <h3 className="text-sm font-semibold text-[#d6e5bb]">{title}</h3>
                    <p className="mt-1 text-xs leading-5 text-[#aeb6ac]">{description}</p>
                  </figcaption>
                </figure>
              ))}
            </div>
          </div>
        </section>
        <section id="features" className="border-t border-[#303a31] bg-[#191f1a]"><div className="mx-auto max-w-6xl px-6 py-20 lg:px-10 lg:py-24"><h2 className="max-w-2xl font-serif text-4xl leading-tight sm:text-5xl">Todo lo que necesitas para tener tu biblioteca a mano.</h2><div className="mt-12 grid gap-x-10 gap-y-10 sm:grid-cols-2 lg:grid-cols-4">{features.map(([title, text]) => <article key={title} className="border-t border-[#465147] pt-5"><h3 className="font-semibold text-[#d6e5bb]">{title}</h3><p className="mt-3 text-sm leading-6 text-[#aeb6ac]">{text}</p></article>)}</div><p className="mt-12 max-w-3xl border-t border-[#303a31] pt-6 text-sm leading-6 text-[#899389]">Estante organiza y lanza juegos instalados; no es una tienda ni descarga juegos. UMU Launcher es una dependencia externa y no se instala automáticamente. Las búsquedas de algunos proveedores pueden requerir credenciales propias.</p></div></section>
      </main>
      <footer className="mx-auto flex max-w-6xl items-center justify-between px-6 py-7 text-sm text-[#899389] lg:px-10"><span>Estante · Biblioteca de juegos para Linux</span><a href="https://github.com/gsanmartindougan/Estante" className="hover:text-white">Código abierto en GitHub ↗</a></footer>
    </div>
  )
}
