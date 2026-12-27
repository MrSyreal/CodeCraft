
pub(super) struct LocalServerSpec {
    pub(super) name: &'static str,
    pub(super) bin: &'static str,
    pub(super) install_cmd: &'static str,
    pub(super) hint: &'static str,
}

pub(super) const LOCAL_SERVERS: &[LocalServerSpec] = &[
    LocalServerSpec {
        name: "Ollama",
        bin: "ollama",
        install_cmd: "curl -fsSL https://ollama.com/install.sh | sh",
        hint: "Standard-Daemon auf http://127.0.0.1:11434",
    },
    LocalServerSpec {
        name: "llama.cpp (llama-server)",
        bin: "llama-server",
        install_cmd: "brew install llama.cpp || sudo apt-get install -y llama.cpp-tools",
        hint: "Lokaler GGUF-Server (OpenAI-kompatibel)",
    },
    LocalServerSpec {
        name: "vLLM",
        bin: "vllm",
        install_cmd: "pip install --upgrade vllm",
        hint: "High-Throughput-Server für GPU-Setups",
    },
    LocalServerSpec {
        name: "LM Studio CLI (lms)",
        bin: "lms",
        install_cmd: "curl -fsSL https://lmstudio.ai/install.sh | sh",
        hint: "Desktop-App & CLI für lokale GGUF-Modelle",
    },
];

pub(super) const POPULAR_OLLAMA_CATALOG: &[(&str, &[(&str, &str)])] = &[
    (
        "Coding & Agenten",
        &[
            ("qwen2.5-coder:1.5b", "Ultra-schnell / Autocomplete"),
            ("qwen2.5-coder:7b", "Schneller Coding-Agent"),
            ("qwen2.5-coder:14b", "Starker Rust/Code-Agent"),
            ("qwen2.5-coder:32b", "Sehr starkes Code-Modell"),
            ("qwen3-coder:30b", "Großes Agenten-Code-Modell"),
            ("devstral:24b", "Repo- & Patch-Spezialist"),
            ("codestral:22b", "Fill-in-Middle & Code"),
            ("deepseek-coder-v2:16b", "MoE-Coding & Diffs"),
            ("starcoder2:15b", "Code-Vervollständigung"),
        ],
    ),
    (
        "Reasoning & Math",
        &[
            ("deepseek-r1:7b", "Kompaktes Reasoning"),
            ("deepseek-r1:14b", "Schrittweises Reasoning"),
            ("deepseek-r1:32b", "Tiefes Reasoning"),
            ("qwq:32b", "Reasoning-Fokus"),
            ("gpt-oss:20b", "Kompaktes Open-Reasoning"),
            ("phi4-reasoning:14b", "Logik & Analyse"),
        ],
    ),
    (
        "Allround, Chat & Vision",
        &[
            ("gemma2:9b", "Ausgewogenes Allround-Modell"),
            ("gemma3:12b", "Moderner Allrounder"),
            ("gemma3:27b", "Starker Allrounder + Vision"),
            ("llama3.1:8b", "Solider Standard-Chat"),
            ("llama3.3:70b", "Schwergewicht (viel VRAM)"),
            ("llama3.2-vision:11b", "Multimodal / Screenshots"),
            ("mistral-small:24b", "EU-Allrounder & Tools"),
            ("qwen2.5:14b", "Starkes Deutsch & Instruktionen"),
        ],
    ),
    (
        "Schnell, Leicht & Spezial",
        &[
            ("qwen2.5:3b", "Sehr leicht für CPU/Laptop"),
            ("llama3.2:3b", "Schneller Kurzkontext"),
            ("nomic-embed-text", "Embeddings / RAG"),
            ("mxbai-embed-large", "Präzise Embeddings"),
        ],
    ),
];


