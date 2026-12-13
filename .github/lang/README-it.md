<p align="center">
  <img src="../../pjassets/WaveR.png" width="200" alt="WaveR Logo">
</p>

<h1 align="center">WaveR</h1>
<p align="center">Un lettore musicale locale semplice e accogliente.</p>
<p align="center"><sub>Si pronuncia Wave-R</sub></p>

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="https://www.shieldcn.dev/github/release/FRANORDE/WaveR.svg?size=sm&amp;mode=dark&amp;font=jetbrains-mono"><img alt="Release" src="https://www.shieldcn.dev/github/release/FRANORDE/WaveR.svg?size=sm&amp;mode=light&amp;font=jetbrains-mono"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="https://www.shieldcn.dev/github/last-commit/FRANORDE/WaveR.svg?variant=secondary&amp;size=sm&amp;mode=dark&amp;font=jetbrains-mono"><img alt="Last commit" src="https://www.shieldcn.dev/github/last-commit/FRANORDE/WaveR.svg?variant=secondary&amp;size=sm&amp;mode=light&amp;font=jetbrains-mono"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="https://www.shieldcn.dev/github/license/FRANORDE/WaveR.svg?variant=ghost&amp;size=sm&amp;mode=dark&amp;font=jetbrains-mono"><img alt="License" src="https://www.shieldcn.dev/github/license/FRANORDE/WaveR.svg?variant=ghost&amp;size=sm&amp;mode=light&amp;font=jetbrains-mono"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="https://www.shieldcn.dev/github/commits/FRANORDE/WaveR.svg?variant=secondary&amp;size=sm&amp;mode=dark&amp;font=jetbrains-mono"><img alt="Commits" src="https://www.shieldcn.dev/github/commits/FRANORDE/WaveR.svg?variant=secondary&amp;size=sm&amp;mode=light&amp;font=jetbrains-mono"></picture>
</p>

# Funzionalità

Riproduce file mp3, flac, wav e ogg

### Pagina Brano

La pagina **Brano** mostra il brano corrente: titolo, artista, album e anno dai tag del file, con la copertina davanti sotto il testo (fino a 256×256).
I file senza tag usano il nome del file; quando non c'è nulla in riproduzione, la pagina lo indica.
Il menu **Visualizza** passa da **Brano** a **Playlist**; WaveR parte sempre da **Brano**.

### Coda

Quando selezioni una cartella, WaveR inserirà automaticamente tutti i brani nella coda.
In alternativa, puoi usare il pulsante `Aggiungi alla coda` e selezionare i brani che desideri.
Puoi rimuovere i brani dalla coda usando il pulsante `X` accanto ad essi.

### Playlist

Apri la pagina **Playlist** dal menu **Visualizza** per gestirle.
L'elenco a sinistra mostra ogni playlist e il numero di brani; selezionandone una, i suoi brani compaiono a destra.
**Riproduci** carica la coda e avvia la riproduzione, la `X` su una riga rimuove quel brano e **Elimina** elimina la playlist.
Crea una playlist vuota con **Nuova playlist...**, salva la coda corrente con **Salva la coda come playlist...**, oppure aggiungi il brano corrente dalla pagina stessa o con tasto destro → **Aggiungi alla playlist** su una riga della coda o della cronologia.
Un brano già presente viene rifiutato e la voce del menu lo indica.
Le playlist sono file `.m3u8` salvati in `~/.waver/playlists/`.

### Volume

Nell'angolo in basso a destra puoi trovare la barra del volume.
Il cursore del volume modifica solo il volume di WaveR, non quello del sistema.

### Impostazioni

Apri **Impostazioni** dalla barra in alto per cambiare tutto in un unico posto:
- **Aspetto**: segui il tema di sistema, oppure forza **Scuro**, **Chiaro** o **Personalizzato** (scegli un colore di sfondo; pulsanti, testo e cursori si adattano per restare leggibili).
- **Lingua**: inglese o italiano.
- **Interfaccia**: mostra o nascondi il bottone riproduzione casuale, il bottone loop, la coda e la cronologia.

### Impostazioni salvate

Lingua, tema, sfondo personalizzato, riproduzione casuale, ripetizione e visibilità dei pannelli vengono salvati in `~/.waver/config/settings.ini` e ripristinati al prossimo avvio.

# Installazione

## Installer (Windows)

Scarica l'ultimo `WaveR-Setup-<version>.exe` dalla [pagina delle release](https://github.com/FRANORDE/WaveR/releases/latest) (usa le release! Scaricare direttamente il codice potrebbe risultare instabile).

Esegui l'installatore e segui la procedura guidata. Per impostazione predefinita WaveR viene installato in `%USERPROFILE%\.waver` e non sono necessari i diritti di amministratore.

La procedura guidata ti permette di scegliere:
- se creare un collegamento sul desktop (viene sempre creata una voce nel Menu Start)

> **Nota:** poiché l'installatore non è firmato digitalmente, Windows SmartScreen potrebbe mostrare un avviso la prima volta.
> Clicca su **Ulteriori informazioni → Esegui comunque**.

### Disinstallazione

Usa **Impostazioni → App → App installate** e rimuovi WaveR.

## Scoop (Windows)

Richiede [Scoop](https://scoop.sh/) installato

---


```
scoop bucket add franorde https://github.com/FRANORDE/scoop-bucket
scoop install waver
```

### Disinstallazione

```
scoop uninstall waver
scoop bucket rm franorde
```

---

Maggiori informazioni su [scoop-bucket](https://github.com/FRANORDE/scoop-bucket/tree/main#installation)

## Linux

WaveR funziona anche su Linux, a partire dalla versione 2.0.0.

### Debian / Ubuntu

Scarica `WaveR_<version>_amd64.deb` dalla [pagina delle release](https://github.com/FRANORDE/WaveR/releases/latest) e installalo:

```
sudo apt install ./WaveR_<version>_amd64.deb
```

Il `.deb` si porta da solo le dipendenze di runtime (ALSA, GTK 3).

### AppImage

Scarica `WaveR_<version>_x86_64.AppImage` dalla [pagina delle release](https://github.com/FRANORDE/WaveR/releases/latest), rendilo eseguibile ed eseguilo:

```
chmod +x WaveR_<version>_x86_64.AppImage
./WaveR_<version>_x86_64.AppImage
```

> Se la tua distribuzione non ha FUSE, eseguilo con `--appimage-extract-and-run`.

### tar.gz portatile

Scarica `WaveR-<version>-linux-x86_64.tar.gz` dalla [pagina delle release](https://github.com/FRANORDE/WaveR/releases/latest), estrailo ed esegui il binario `WaveR`.
Richiede ALSA e GTK 3 installati nel sistema.

### Arch Linux

Scarica `PKGBUILD` dalla [pagina delle release](https://github.com/FRANORDE/WaveR/releases/latest), poi compila e installa. `makepkg` scarica da solo il tarball sorgente e ne verifica il checksum SHA-512:

```
makepkg -fi
```

### Disinstallazione

- `.deb`: `sudo apt remove waver`
- Arch: `sudo pacman -R waver`
- AppImage e tar.gz: elimina semplicemente il file o la cartella

> **Aggiornamento da 2.2.0 o precedenti:** l'id dei pacchetti Linux è cambiato
> da `wave-r` a `waver`. Rimuovi una volta il vecchio pacchetto
> (`sudo apt remove wave-r` o `sudo pacman -R wave-r`) prima di installare
> questa versione.

# Utilizzo

Apri WaveR dal Menu Start o dal collegamento sul desktop (se creato).
Quindi seleziona `Apri file` o `Aggiungi cartella` e seleziona il tuo brano o la tua cartella.

<p>
  <img src="../../pjassets/WaveRphoto.png" width="500" style="max-width:100%;" alt="WaveR Photo">
</p>

# Compilazione dal codice sorgente

Questo è necessario solo se vuoi compilare WaveR da solo.

**Prerequisito:** Devono essere installati [Rust](https://rustup.rs) e [Git](https://git-scm.com/install/).
Su Linux la compilazione richiede anche i pacchetti di sviluppo di ALSA e GTK 3 (es. su Debian/Ubuntu: `sudo apt install libasound2-dev libgtk-3-dev pkg-config`).

```
git clone https://github.com/FRANORDE/WaveR.git
cd WaveR
cargo build --release
```

L'eseguibile si troverà in `target/release/` (`WaveR.exe` su Windows, `WaveR` su Linux).

# Note, riconoscimenti e licenze

## Note

- È stata utilizzata un po' di IA per lo sviluppo, ma il codice è stato revisionato e testato manualmente.
- Il software libero e open-source è il miglior software in assoluto.

## Ringraziamenti a

- [Inno Setup](https://jrsoftware.org/isinfo.php) per l'ottimo sistema di installazione
- [egui/eframe](https://github.com/emilk/egui) per la semplice interfaccia grafica (GUI)
- [rodio](https://github.com/RustAudio/rodio) per la libreria di riproduzione audio in Rust
- [rfd](https://github.com/PolyMeilex/rfd) per le finestre di dialogo native dei file
- Tu, per aver scelto di usare WaveR!

## Licenze

Dopo l'installazione tramite l'installatore, tutte le licenze possono essere trovate anche nella cartella `licenses` accanto all'applicazione.

----

WaveR è rilasciato sotto [Licenza MIT](../LICENSE).

WaveR è realizzato con [egui/eframe](https://github.com/emilk/egui) e altre librerie open-source in Rust. Le loro licenze (principalmente MIT e Apache-2.0) sono elencate in [THIRD-PARTY-NOTICES.txt](../licenses/THIRD-PARTY-NOTICES.txt).

### Marchi registrati

WaveR è un progetto indipendente della community e non è affiliato con altre app o prodotti che condividono un nome simile.
