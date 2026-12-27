//! English and Italian messages shared by the library, CLI and full-screen UI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    Italian,
}

macro_rules! messages {
    ($($key:ident => ($en:literal, $it:literal),)*) => {
        impl Language {
            $(pub fn $key(self) -> &'static str {
                match self { Self::English => $en, Self::Italian => $it }
            })*
        }
    };
}

messages! {

    // Conversation tree
    truncated => ("More notices omitted, check files separately", "Altri avvisi omessi, verifica singolarmente"),
    missing_mapping => ("missing mapping, export raw JSON", "mapping assente: esporta il JSON raw"),
    node_limit => ("more than 20000 nodes in conversation", "oltre 20000 nodi nella chat"),
    invalid_date => ("invalid conversation date", "data chat non valida"),
    missing_date => ("Missing date, Open WebUI may use import time", "Data assente, Open WebUI può assegnare quella di importazione"),
    invalid_title => ("ChatGPT title must be text", "titolo ChatGPT non testuale"),
    invalid_id => ("invalid ID", "ID non valido"),
    incomplete_node => ("incomplete node or ID too long", "nodo incompleto o ID troppo lungo"),
    missing_role => ("missing role", "ruolo mancante"),
    invalid_role => ("invalid role", "ruolo non valido"),
    invalid_message_date => ("invalid message date", "data messaggio non valida"),
    nul_text => ("Open WebUI does not support NUL in text", "testo con carattere NUL non supportato da Open WebUI"),
    model_limit => ("too many models or model name too long", "troppi modelli o nome troppo lungo"),
    no_messages => ("no messages", "nessun messaggio"),
    single_root => ("expected a single root", "attesa una radice"),
    cycle => ("cycle or duplicate child", "ciclo o figlio duplicato"),
    missing_children => ("missing children", "children assente"),
    invalid_child => ("invalid child", "figlio non valido"),
    relationship => ("inconsistent relationship", "relazione incoerente"),
    disconnected => ("disconnected nodes or cycle", "nodi isolati o ciclo"),
    fallback_branch => ("Active node missing or invalid, using last leaf", "Ramo attivo assente o non valido, uso ultima foglia"),
    nul_title => ("NUL in title is unsupported", "titolo con NUL non supportato"),

    // Batch
    chat_limit => ("more than 5000 chats", "oltre 5000 chat"),
    text_limit => ("text exceeds 8 MiB", "testo oltre 8 MiB"),
    utf8 => ("convert text to UTF-8", "converti il testo in UTF-8"),
    empty_markdown => ("empty Markdown", "Markdown vuoto"),
    message_limit => ("too many messages", "troppi messaggi"),
    verbatim => ("Text: verbatim transcript as one user message, no inferred roles or dates", "Testo: trascrizione integrale in un solo messaggio user, senza ruoli o date ricostruiti"),
    invalid_json => ("invalid JSON, check the reported position", "JSON non valido, controlla la posizione indicata"),
    batch_nodes => ("over 100000 nodes, split the batch", "oltre 100000 nodi, separa il batch"),
    batch_bytes => ("batch exceeds 128 MiB", "superato limite batch 128 MiB"),
    file_limit => ("maximum 256 files", "massimo 256 file"),
    no_input => ("no input", "nessun input"),
    batch_messages => ("over 100000 messages, split the batch", "oltre 100000 messaggi, separa il batch"),
    empty_jsonl => ("empty JSONL", "JSONL vuoto"),

    // Files and archives
    open_file => ("check path and permissions, symlinks excluded", "controlla percorso e permessi, link simbolici esclusi"),
    regular_file => ("expected a regular file within the 128 MiB batch limit", "serve un file regolare nel limite di 128 MiB complessivi"),
    extensions => ("use .md, .txt, .json, .jsonl, .ndjson or .zip in the correct mode", "usa .md, .txt, .json, .jsonl, .ndjson o .zip nella modalità adatta"),
    truncated_zip => ("truncated or unrecognized ZIP", "ZIP troncato o formato non riconosciuto"),
    zip_limits => ("ZIP64, multi-disk or more than 10000 entries", "ZIP64, multidisco o oltre 10000 voci"),
    unreadable_zip => ("unreadable or incomplete ZIP", "ZIP non leggibile o incompleto"),
    duplicate_entries => ("duplicate ZIP entries or inconsistent count", "voci ZIP duplicate o conteggio incoerente"),
    mixed_exports => ("separate the two exports in this archive", "due esportazioni diverse nello ZIP, separale"),
    empty_zip => ("no compatible files in ZIP", "ZIP senza file compatibili"),
    compression => ("unsupported compression or encrypted archive", "compressione non supportata o archivio cifrato"),
    corrupt_zip => ("corrupt ZIP data or inconsistent size", "dati ZIP corrotti o dimensione incoerente"),
    incomplete_member => ("incomplete ZIP member", "voce ZIP incompleta"),

    // Input formats
    native_version => ("Unsupported ChatTransit format or version", "Formato o versione ChatTransit non supportati"),
    expected_object => ("expected a JSON object", "atteso oggetto JSON"),
    timestamp => ("invalid timestamp, use Unix seconds", "timestamp non valido, servono secondi Unix"),
    title_type => ("title must be text", "titolo non testuale"),
    expected_messages => ("expected messages or ChatGPT mapping", "atteso messages oppure mapping ChatGPT"),
    message_count => ("expected 1 to 20000 messages", "servono da 1 a 20000 messaggi"),
    role_required => ("missing role", "ruolo mancante"),
    message_array => ("use a message array [{...}]", "usa un array di messaggi [{...}]"),
    empty_array => ("empty array", "array vuoto"),
    expected_heading => ("expected # Title on first line", "prima riga richiesta # Titolo"),
    before_role => ("text before first role", "testo prima del primo ruolo"),
    unclosed_fence => ("unclosed code block", "blocco di codice non chiuso"),
    missing_headings => ("missing ## user or ## assistant headings", "mancano le intestazioni ## user o ## assistant"),

    // JSON validation
    json_limits => ("too many JSON values or more than 64 levels, split input", "troppi valori JSON o più di 64 livelli, separa i file"),
    valid_json => ("valid JSON value", "valore JSON valido"),
    json_string => ("text over 8 MiB or contains NUL", "testo oltre 8 MiB o con NUL"),
    json_array => ("array exceeds 20000 elements", "array oltre 20000 elementi"),
    json_object => ("oversized object or key", "oggetto o chiave troppo grande"),
    duplicate_key => ("duplicate JSON key, remove the duplicate", "chiave JSON duplicata, rimuovi il doppione"),

    // Command line
    cancelled => ("Input closed, conversion cancelled", "input terminato, conversione annullata"),
    already_selected => ("Already selected", "Già selezionato"),
    selection_limit => ("Limit of 256 files", "Limite di 256 file"),
    missing_file => ("Missing or unsupported file. Enter a path without quotes.", "File assente o non regolare. Usa un percorso senza virgolette."),
    list_limit => ("Showing up to 10000 entries", "Elenco limitato a 10000 voci"),
    browse => ("BROWSE", "SFOGLIA"),
    navigation => ("n/p page · .. up · Enter done", "n/p pagina · .. su · Invio fine"),
    number => ("Number", "Numero"),
    invalid_path => ("Path is not UTF-8", "Percorso non UTF-8"),
    unavailable => ("Unavailable selection", "Scelta non disponibile"),
    json_filename => ("use a .json filename", "scegli un nome con estensione .json"),
    folder => ("folder missing or not writable", "cartella assente o non scrivibile"),
    save_error => ("cannot save, check permissions and use an unused name", "salvataggio fallito, usa un nome libero e controlla i permessi"),
    preview => ("PREVIEW", "ANTEPRIMA"),
    modes => ("1  Auto · JSON, JSONL, MD, TXT, ZIP\n2  Text only · MD and TXT including ZIP\nq  Quit", "1  Automatico · JSON, JSONL, MD, TXT, ZIP\n2  Solo testi · MD e TXT anche in ZIP\nq  Esci"),
    mode => ("Mode [1]", "Modalità [1]"),
    choose_mode => ("Choose 1, 2 or q", "Scegli 1, 2 o q"),
    sources => ("01  SOURCES", "01  SORGENTI"),
    source_help => ("Path or directory · b browse\n- remove last · q quit\nEnter to check", "Percorso o cartella · b sfoglia\n- rimuovi ultimo · q esci\nInvio per verificare"),
    destination => ("02  Output [openwebui.json] · - back", "02  Output [openwebui.json] · - indietro"),
    confirm => ("Save [y/N] · p first message · - back", "Salva [s/N] · p primo messaggio · - indietro"),
    path_encoding => ("path is not UTF-8", "percorso non UTF-8"),
    help => ("chattransit [--lang en|it] [--simple]\nchattransit [--lang en|it] [--md] (-o NEW.json | --check) FILE ...\nchattransit [--lang en|it] --help | --version\nRun without options for the interactive menu.", "chattransit [--lang en|it] [--simple]\nchattransit [--lang en|it] [--md] (-o NUOVO.json | --check) FILE ...\nchattransit [--lang en|it] --help | --version\nSenza argomenti apre il menu."),
    usage => ("see chattransit --help", "vedi chattransit --help"),

    // Terminal
    large_directory => ("Directory too large, use --simple", "Cartella troppo grande, usa --simple"),
    files_title => ("01  Files", "01  File"),
    queue => ("Queue", "Coda"),
    review => ("02  Review", "02  Verifica"),
    diagnostics => ("Diagnostics", "Diagnostica"),
    save => ("03  Save", "03  Salva"),
    text => ("text", "testi"),
    move_files => ("↑↓ move  Enter open/mark  ← up", "↑↓ muovi  Invio apri/segna  ← su"),
    file_keys => ("v check  c queue  m mode  q quit", "v verifica  c coda  m modo  q esci"),
    move_queue => ("↑↓ move   Del remove", "↑↓ muovi   Canc rimuovi"),
    queue_keys => ("Esc files  v check  q quit", "Esc file   v verifica   q esci"),
    move_chat => ("↑↓ chat  p text  a notes", "↑↓ chat  p testo  a note"),
    review_keys => ("Enter save  Esc files  q quit", "Invio salva  Esc file  q esci"),
    details => ("Conversion details", "Dettagli della conversione"),
    scroll => ("↑↓ scroll", "↑↓ scorri"),
    back => ("Esc back  q quit", "Esc indietro  q esci"),
    output_hint => ("New JSON file · no overwrite", "Nuovo file JSON · nessuna sovrascrittura"),
    edit_path => ("Type path · Ctrl+U clear", "Scrivi percorso · Ctrl+U svuota"),
    confirm_keys => ("Enter confirm   Esc cancel", "Invio conferma   Esc annulla"),
    attachments => ("  Attachments   excluded", "  Allegati      esclusi"),
    missing => ("missing", "assente"),
    empty => ("No items", "Nessun elemento"),
    minimum => ("Minimum 35×9", "Minimo 35×9"),
    quit => ("Esc to quit", "Esc per uscire"),
    excluded => ("Attachments and internal metadata excluded", "Allegati e metadati interni esclusi"),
    correct_file => ("Remove file with Del or fix it and press v", "Rimuovi il file con Canc o correggilo e premi v"),
    maximum_files => ("Maximum 256 files", "Massimo 256 file"),
}
impl Language {
    pub fn prefer_parts(self, id: impl std::fmt::Debug) -> String {
        match self {
            Self::English => format!("Node {id:?} · parts and text both present, using parts"),
            Self::Italian => format!("Nodo {id:?} · presenti parts e text, priorità a parts"),
        }
    }
    pub fn labelled_role(self, role: impl std::fmt::Debug) -> String {
        match self {
            Self::English => format!("Warning: role {:?} stored as labelled assistant", role),
            Self::Italian => format!(
                "Attenzione: ruolo {:?} reso come assistant con etichetta",
                role
            ),
        }
    }
    pub fn omitted_content(self, omitted: impl std::fmt::Display) -> String {
        match self {
Self::English => format!("Warning: {omitted} instances of attachments, non-text or empty content"),
Self::Italian => format!("Attenzione: {omitted} segnalazioni di allegati, parti non testuali o contenuti vuoti"),
}
    }
    pub fn file_summary(self, path: impl std::fmt::Debug, count: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("{path:?} · {} chats", count),
            Self::Italian => format!("{path:?} · {} chat", count),
        }
    }
    pub fn jsonl_line(self, line: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("JSONL line {}", line),
            Self::Italian => format!("riga JSONL {}", line),
        }
    }
    pub fn jsonl_record(self, line: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("JSONL line {}: expected one conversation per line", line),
            Self::Italian => format!("riga JSONL {}: serve una sola chat per riga", line),
        }
    }
    pub fn unsafe_path(self, index: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("unsafe ZIP path at entry {}", index),
            Self::Italian => format!("percorso ZIP non sicuro alla voce {}", index),
        }
    }
    pub fn skipped_json(self, count: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!(
                "ZIP · skipped {} secondary JSON files, open separately if they contain chats",
                count
            ),
            Self::Italian => format!(
                "ZIP · {} JSON secondari ignorati, aprili separatamente se contengono chat",
                count
            ),
        }
    }
    pub fn selected_entries(
        self,
        selected: impl std::fmt::Display,
        total: impl std::fmt::Display,
    ) -> String {
        match self {
            Self::English => format!(
                "ZIP · selected {} of {} entries, others excluded",
                selected, total
            ),
            Self::Italian => format!(
                "ZIP · {} di {} voci selezionate, altre escluse",
                selected, total
            ),
        }
    }
    pub fn zip_ratio(self, name: impl std::fmt::Debug) -> String {
        match self {
            Self::English => format!("excessive ZIP size or compression ratio for {name:?}"),
            Self::Italian => format!("dimensione o rapporto ZIP eccessivo per {name:?}"),
        }
    }
    pub fn entry(self, name: impl std::fmt::Debug) -> String {
        match self {
            Self::English => format!("entry {name:?}"),
            Self::Italian => format!("voce {name:?}"),
        }
    }
    pub fn unknown_field(self, key: impl std::fmt::Debug) -> String {
        match self {
            Self::English => format!("unknown field {key:?}, see README"),
            Self::Italian => format!("campo non previsto {key:?}, vedi README"),
        }
    }
    pub fn message(self, no: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("message {no}"),
            Self::Italian => format!("messaggio {no}"),
        }
    }
    pub fn unknown_role(self, no: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("message {no}, unknown role"),
            Self::Italian => format!("messaggio {no}, ruolo sconosciuto"),
        }
    }
    pub fn content_type(self, no: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("message {no}, content must be text"),
            Self::Italian => format!("messaggio {no}, content deve essere testo"),
        }
    }
    pub fn assistant_model(self, no: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("message {no}, model only allowed for assistant"),
            Self::Italian => format!("messaggio {no}, model ammesso solo per assistant"),
        }
    }
    pub fn selection(
        self,
        directory: impl std::fmt::Debug,
        count: impl std::fmt::Display,
    ) -> String {
        match self {
            Self::English => format!("{:?} · {} selected", directory, count),
            Self::Italian => format!("{:?} · {} scelti", directory, count),
        }
    }
    pub fn saved(self, dest: impl std::fmt::Debug) -> String {
        match self {
            Self::English => {
                format!("✓ Saved to {dest:?}\nOpen WebUI → Settings → Data Controls → Import Chats")
            }
            Self::Italian => format!(
                "✓ Salvato in {dest:?}\nOpen WebUI → Impostazioni → Controlli dati → Importa chat"
            ),
        }
    }
    pub fn summary(
        self,
        title: impl std::fmt::Display,
        messages: impl std::fmt::Display,
        leaves: impl std::fmt::Display,
    ) -> String {
        match self {
            Self::English => format!("{} · messages {} · leaves {}", title, messages, leaves),
            Self::Italian => format!("{} · msg {} · foglie {}", title, messages, leaves),
        }
    }
    pub fn remaining(self, count: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("… {} more", count),
            Self::Italian => format!("… altre {}", count),
        }
    }
    pub fn total(self, count: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!(
                "{} chats · text only\nAttachments and internal metadata excluded.",
                count
            ),
            Self::Italian => format!(
                "{} chat · solo testo\nAllegati e metadati interni esclusi.",
                count
            ),
        }
    }
    pub fn files(self, count: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("{} files", count),
            Self::Italian => format!("{} file", count),
        }
    }
    pub fn retry(self, error: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("! {}\nRemove the last file with - or quit with q.", error),
            Self::Italian => format!(
                "! {}\nCorreggi la selezione con - oppure esci con q.",
                error
            ),
        }
    }
    pub fn selected(
        self,
        count: impl std::fmt::Display,
        mode: impl std::fmt::Display,
        directory: impl std::fmt::Display,
    ) -> String {
        match self {
            Self::English => format!("{} selected · {} · {}", count, mode, directory),
            Self::Italian => format!("{} scelti · {} · {}", count, mode, directory),
        }
    }
    pub fn chat_row(
        self,
        index: usize,
        messages: impl std::fmt::Display,
        leaves: impl std::fmt::Display,
        title: impl std::fmt::Display,
    ) -> String {
        match self {
            Self::English => format!(
                "{:02}  {} msg  {} leaves  {}",
                index, messages, leaves, title
            ),
            Self::Italian => format!(
                "{:02}  {} msg  {} foglie  {}",
                index, messages, leaves, title
            ),
        }
    }
    pub fn review_counts(
        self,
        files: impl std::fmt::Display,
        chats: impl std::fmt::Display,
        notes: impl std::fmt::Display,
    ) -> String {
        match self {
            Self::English => format!("{} files · {} chats · {} notes", files, chats, notes),
            Self::Italian => format!("{} file · {} chat · {} note", files, chats, notes),
        }
    }
    pub fn active_path(self, messages: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("  ACTIVE PATH   {} messages", messages),
            Self::Italian => format!("  RAMO ATTIVO   {} messaggi", messages),
        }
    }
    pub fn model(self, model: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("  Model         {model}"),
            Self::Italian => format!("  Modello       {model}"),
        }
    }
    pub fn last_role(self, role: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("  Last role     {}", role),
            Self::Italian => format!("  Ultimo ruolo  {}", role),
        }
    }
    pub fn preview_text(self, text: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("Text · {}", text),
            Self::Italian => format!("Testo · {}", text),
        }
    }
    pub fn unix_time(self, timestamp: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("Text only · Unix time {}", timestamp),
            Self::Italian => format!("Solo testo · data Unix {}", timestamp),
        }
    }
    pub fn saved_count(self, path: impl std::fmt::Debug, count: impl std::fmt::Display) -> String {
        match self {
            Self::English => format!("✓ Saved to {path:?} · {} chats", count),
            Self::Italian => format!("✓ Salvato in {path:?} · {} chat", count),
        }
    }
}
