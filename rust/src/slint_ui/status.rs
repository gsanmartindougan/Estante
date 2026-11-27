use super::*;

pub(super) fn set_status(window: &ListWindow, spanish: &str, english: &str) {
    window.set_save_message(if window.get_english_ui() {
        english.into()
    } else {
        spanish.into()
    });
}

pub(super) fn set_status_error(
    window: &ListWindow,
    spanish: &str,
    english: &str,
    error: impl std::fmt::Display,
) {
    window.set_save_message(
        if window.get_english_ui() {
            format!("{english}{error}")
        } else {
            format!("{spanish}{error}")
        }
        .into(),
    );
}

pub(super) fn localize_provider_error(window: &ListWindow, error: String) -> String {
    if !window.get_english_ui() {
        return error;
    }
    if let Some(reason) = error.strip_prefix("No se pudo iniciar curl: ") {
        return format!("Could not start curl: {reason}");
    }
    match error.as_str() {
        "No se encontró el juego en SteamGridDB." => "Game not found in SteamGridDB.",
        "ID de SteamGridDB no válido." => "Invalid SteamGridDB ID.",
        "Campo de imagen no válido." => "Invalid artwork field.",
        "La dirección de imagen no pertenece al proveedor seleccionado." => {
            "The image URL does not belong to the selected provider."
        }
        "El proveedor devolvió una imagen no válida." => {
            "The provider returned an invalid image."
        }
        "Configura las credenciales de IGDB y escribe un título." => {
            "Configure IGDB credentials and enter a title."
        }
        "IGDB no devolvió un token de acceso." => "IGDB did not return an access token.",
        "Escribe el nombre del juego para buscar en Steam."
        | "Escribe un título para buscar en Steam." => "Enter a game title to search Steam.",
        "Steam no devolvió resultados." => "Steam returned no results.",
        "Steam no encontró el juego." => "Steam could not find the game.",
        "Steam devolvió un ID no válido." | "Identificador de Steam no válido." => {
            "Steam returned an invalid ID."
        }
        "Steam no tiene una ficha disponible para este juego." => {
            "Steam has no metadata for this game."
        }
        "Steam no tiene capturas disponibles para este juego." => {
            "Steam has no screenshots for this game."
        }
        "Añade tu clave de SteamGridDB en Ajustes." => "Add your SteamGridDB key in Settings.",
        "Ruta SteamGridDB no válida." => "Invalid SteamGridDB route.",
        "SteamGridDB no pudo completar la búsqueda." => {
            "SteamGridDB could not complete the search."
        }
        "Respuesta de SteamGridDB no válida." => "Invalid response from SteamGridDB.",
        "Solo se permiten direcciones HTTPS." => "Only HTTPS URLs are allowed.",
        "Escribe un nombre de juego para buscar en Wikidata." => {
            "Enter a game title to search Wikidata."
        }
        "Identificador de Wikidata no válido." => "Invalid Wikidata identifier.",
        "Wikidata no devolvió la ficha solicitada." => "Wikidata returned no requested metadata.",
        "No se pudo sincronizar la consulta a Wikidata." => {
            "Could not synchronize the Wikidata query."
        }
        "No se pudo consultar Wikidata." => "Could not query Wikidata.",
        _ => return error,
    }
    .to_owned()
}
