# musica-stats

Estadísticas de tu música en el teléfono, a partir del historial de Spotify y de lo que registra ListenBrainz.

## Qué hace

- Importa el historial de reproducción ampliado de Spotify.
- Sincroniza las escuchas nuevas desde ListenBrainz, iniciando sesión con MusicBrainz.
- Muestra rankings de artistas, canciones y álbumes por semana, mes, trimestre o todo el historial.
- Gráficos, últimas escuchas y un calendario para ver qué sonó cada día.

El historial se guarda en el teléfono. La única conexión es para descargar tus escuchas de ListenBrainz, que allí son públicas.

## Cómo está armado

- `src/`: la lógica, en Rust, sin nada de la interfaz.
- `src-tauri/`: el puente con la app (Tauri 2).
- `ui/`: la interfaz (Vue 3).

## Compilar

Pruebas de la lógica:

```bash
cargo test
```

APK de prueba para Android, con Docker:

```bash
./docker/apk.sh
```

Para que funcione el inicio de sesión, registrá una aplicación en
[MusicBrainz](https://musicbrainz.org/account/applications) con la dirección de vuelta
`local.musicastats.app://auth` y creá `src-tauri/oauth.env`:

```
MB_CLIENT_ID=...
MB_CLIENT_SECRET=...
```

## Licencia

[GPL-3.0 o posterior](LICENSE).
