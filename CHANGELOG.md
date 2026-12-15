# Changelog / Historial de cambios

## apple-v0.3.3-rc.4 — 2026-12-15

- **EN** — Startup now reads the same Apple audio settings that F5 and controller actions save. The panel sends the displayed level on each save and waits for readback. A failed write or missing confirmation leaves the panel open with a message.
- **ES** — El arranque ahora lee los mismos ajustes de audio de Apple que guardan F5 y el mando. El panel envía el nivel mostrado al guardar y espera la verificación del archivo. Si falla la escritura o falta la confirmación, el panel sigue abierto con un aviso.

## apple-v0.3.3-rc.3 — 2026-12-15

- **EN** — F5 uses a shared volume value for live preview, save and cancel. Closing without saving discards the preview. The station gain and limiter are unchanged. Install both compiled files together.
- **ES** — F5 comparte el valor de volumen con el mod para escuchar los cambios al mover la barra, guardarlos o cancelarlos. Cerrar sin guardar descarta la prueba. Se conservan la ganancia y el limitador. Instala los dos binarios juntos.

## apple-v0.3.3-rc.2 — 2026-12-15

- **EN** — The in-game F5 panel can save station volume from 0 to 200% without changing key bindings. The icon now waits for a 300 ms hold and resets when the game reports a pause, the input is released or the game loses focus.
- **ES** — El panel F5 en partida permite guardar el volumen de la emisora del 0 al 200 % sin cambiar los atajos. El icono espera una pulsación de 300 ms y reinicia la espera al detectar pausa, soltar el botón o perder el foco.

## apple-v0.3.3-rc.1 — 2026-12-15

### English

- Volume recovery now checks that the mixer is still at the mod’s attenuation level. A user setting of zero stays at zero. Invalid saved levels no longer default to full volume. Unknown explicit player IDs are ignored.
- The icon timer runs only while the radio wheel is requested. The panel still responds to menu commands while idle.
- The Windows workflow now builds the panel and checks each ZIP entry against the four distribution files using SHA-256. Rust build paths under the user profile are remapped.
- Local Windows tests passed. In-game validation and hosted CI are pending. The original station slots and English name lookup remain in use.

### Español

- La recuperación comprueba que el mezclador siga en el nivel de atenuación del mod. Si el usuario pone el volumen en cero, se mantiene en cero. Los niveles guardados inválidos ya no se interpretan como volumen máximo. Se ignoran los identificadores explícitos de reproductor desconocidos.
- El temporizador del icono solo funciona mientras se solicita la rueda de radio. El panel sigue respondiendo al comando del menú en reposo.
- El flujo de Windows ahora compila el panel y compara cada entrada del ZIP con los cuatro archivos de distribución mediante SHA-256. Se sustituyen las rutas del perfil de usuario al compilar Rust.
- Pasaron las pruebas locales de Windows. Faltan la validación en partida y la ejecución remota. Se mantienen los espacios de emisoras originales y la búsqueda del nombre en inglés.

## 0.3.2 — 2026-12-13 (Paraguay) / 2026-12-14 (UTC)

Stable release / Versión estable.

### English

- Apple Music for Windows session controls and audio integration using Windows APIs.
- Continuous radio by default, manual pause respected, automatic-pause fallback.
- Configurable keyboard and controller actions through the F5 controls panel.
- Custom station image and editable volume/settings.
- Playback and controls tested by the project owner with Windows 10, VODKA 0.7.0 and game build 1.0.2.1.
- Audio and the station icon worked throughout a two-hour gameplay session with no reported issues.
- Station image/overlay behavior may vary; other configurations are not yet verified.

### Español

- Controles e integración de audio de Apple Music para Windows mediante APIs de Windows.
- Radio continua predeterminada, respeto de la pausa manual y pausa automática de respaldo.
- Acciones de teclado y mando configurables mediante el panel F5.
- Imagen de emisora y ajustes de volumen editables.
- Reproducción y controles probados por el propietario con Windows 10, VODKA 0.7.0 y juego 1.0.2.1.
- El audio y el icono de la emisora funcionaron durante dos horas de juego sin incidencias.
- El icono y el indicador pueden variar; otras configuraciones aún no se han verificado.

[Release / Descarga](https://github.com/Emerydomic/VI-Radio-Apple-Music/releases/tag/apple-v0.3.2)

## Unreleased / Sin publicar

- Improved bilingual documentation, issue templates and project roadmap.
- Mejoras de documentación bilingüe, plantillas de errores y hoja de ruta.

These are repository improvements, not changes to the released binary. / Estos cambios son del repositorio, no del binario publicado.
