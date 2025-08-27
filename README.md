# Strava Offline TUI & Peak Tracker

Un'applicazione **TUI in Rust** per sincronizzare, analizzare e catalogare offline le attività Strava.
Il progetto permette di avere un database locale delle proprie attività, statistiche personalizzate e un catalogo delle vette raggiunte tramite analisi dei file GPX.

---

## Funzionalità
- **Sincronizzazione offline** con le API di Strava (attività, dettagli, GPX).
- **Database SQLite** per salvare:
  - attività (tipo, data, distanza, durata, file GPX)
  - vette (importate da dataset OSM/OpenTopoMap)
  - relazione attività ↔ vette raggiunte
- **Analisi GPX**:
  - parsing dei tracciati
  - matching con vette conosciute (basato su posizione ed elevazione)
  - aggiornamento automatico del catalogo delle cime
- **Interfaccia TUI**:
  - elenco attività con filtri (per data, tipo, distanza)
  - statistiche aggregate (km, dislivello, istogrammi mensili)
  - dettaglio attività con elenco delle vette
  - catalogo completo delle cime raggiunte

---

## Stack Tecnologico
- **Linguaggio**: Rust
- **TUI**: [`ratatui`](https://github.com/tui-rs-revival/ratatui) + `crossterm`
- **Database**: SQLite con [`sqlx`](https://github.com/launchbadge/sqlx)
- **GPX parsing**: [`gpx`](https://crates.io/crates/gpx)
- **Geospaziale**: [`geo`](https://crates.io/crates/geo), [`rstar`](https://crates.io/crates/rstar)
- **API Strava**: `reqwest` (o [`strava-rs`](https://github.com/robjtede/strava-rs))
- **Config**: `serde` + `toml`

---

## Workflow
1. **Sync**: scarica attività Strava e salva nel DB.
2. **Analyze**: analizza i GPX, confronta con le vette note e aggiorna il catalogo.
3. **TUI**: esplora attività, statistiche e cime raggiunte in modalità offline.

---

##TODO
- load_auth_config
- refresh_token
- save_token
- when token not found
