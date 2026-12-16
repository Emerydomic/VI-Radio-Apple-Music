# Changelog / Historial de cambios

## v0.3.3 — 2026-12-16 · Stable

### English
- F5 controls now preview and save station volume from 0% to 200%, with save confirmation.
- Audio startup reads the Apple Music settings from `apple_radio.toml`.
- Invalid saved mixer values no longer default to full volume. A user-set zero volume is preserved.
- The radio badge waits for the wheel and is suppressed in the pause menu.
- The idle badge timer stops while the radio wheel is closed.
- Validation: 97 automated tests passed, 11 hardware or live-session tests were skipped. Maintainer reports in-game checks on VODKA and LARP City. The release log confirms F5 save at 200% and audio initialization at 200%. No 7.1, VISE, unlocked-station, or comparative loudness claim is made.
- Performance: no measured CPU or memory improvement is claimed. The idle timer does less work when the wheel is closed.

### Español
- Los controles F5 permiten escuchar la vista previa y guardar el volumen de la emisora del 0 % al 200 %, con confirmación del guardado.
- El audio carga los ajustes de Apple Music desde `apple_radio.toml`.
- Los valores inválidos del mezclador ya no se convierten en volumen máximo. Se conserva el volumen cero elegido por el usuario.
- El icono espera a que se abra la rueda y se oculta en el menú de pausa.
- El temporizador del icono se detiene mientras la rueda está cerrada.
- Validación: pasaron 97 pruebas automatizadas y se omitieron 11 pruebas que requieren hardware o una sesión activa. El responsable reporta pruebas en partida con VODKA y LARP City. El registro de la versión confirma el guardado F5 al 200 % y la carga de audio al 200 %. No se afirma compatibilidad 7.1, VISE, emisoras desbloqueadas ni superioridad de volumen.
- Rendimiento: no se afirma una mejora medida de CPU o memoria. El temporizador trabaja menos cuando la rueda está cerrada.
 — 2026-12-15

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
