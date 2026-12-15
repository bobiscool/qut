# How Qut turns an edit into a film

An agent makes the editorial decisions. Qut compiles those decisions into a frame plan and executes it locally. The same project can run from a terminal, a [Cursor or Codex skill](../skills/qut/SKILL.md), or another application that can write a file and read JSON.

```mermaid
flowchart LR
    A["Agent + footage"] --> B["JSON edit"]
    B --> C["Rust frame plan"]
    C --> D["AVFoundation · macOS"]
    C --> E["Media Foundation · Windows"]
    C --> F["WebCodecs · Linux or explicit Web"]
    D --> G["Draft or final MP4"]
    E --> G
    F --> G
    G --> H["Studio review"]
    H -->|Revision by shot ID| B
```

