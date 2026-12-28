# OpenSurf - FOS Surface Analysis

OpenSurf is a **desktop tool** for post-processing and analyzing height maps. It allows you to:

* **Visualize** height maps in 2D with customizable color scales.
* **Adjust and correct** height maps with statistical tools for leveling, smoothing, and more.
* **Correlate** height maps with custom labels and gradient extrema.
* **Mark, analyze, and compare** regions with selection tools and built-in topographic metrics.
* **Extend with Python** to explore and manipulate data in your own way.

> ⚠️ **Legacy Python prototype**
>
> This project is a Rust rewrite of an earlier Python prototype. That prototype explored some features that aren't in OpenSurf yet, but it is unmaintained, its implementations are less complete, and it is kept only as a historical reference: [link](https://github.com/01b37105-2e27-549f-bcae-09339270604b/s2i)

OpenSurf is written in pure **Rust** for speed and efficiency. It uses [`eframe/egui`](https://github.com/emilk/egui) for the GUI and supports Python modules for custom functionality. It is lightweight in **RAM and CPU usage**, parsing and displaying huge height maps fluidly. It runs on **Windows, macOS, and Linux**.

It’s stable for daily use but still **under development**, mainly driven by the creator’s own needs. Contributions, feature ideas, and pull requests are welcome.

> ⚠️ **AI Use in Development**
>
> OpenSurf development is **not AI-driven**. We aim to make a limited, educated, and responsible use of AI tools. Pull requests that are obviously and poorly AI-generated will be automatically rejected.

![Application Screenshot](assets/app_illustration.png)

# ⚙️ Installation

## First Option - Prebuilt binaries

When 1.0 will be achieved the latest release will be available from [Releases](#) for your platform.

## Second Option - Build from source

This option requires `Git` and `Rust`, see instructions at [git-scm.com](https://git-scm.com/install/) and [rustup.rs](https://rustup.rs) to install them.

### 1. Clone the repository

```bash
git clone https://github.com/01b37105-2e27-549f-bcae-09339270604b/OpenSurf.git
cd opensurf
```

### 2. Build and run

```bash
cargo build --release
cargo run
```

# ✨ Features

## 🆗 Fully functional

* **2D Height Map Visualization**: Custom color scales, zoom & pan.

## 🔄 Actively developed

* **Data Correction & Analysis**: Leveling, smoothing, filtering, and statistical analysis.
* **Region Selection**: Draw, analyze, and compare topographic regions.

## ↪️ Will follow

* **Python Extensibility**: Load custom Python modules for advanced analysis.

# 📂 File Structure

```
OpenSurf/
├── assets/                 # Logos, icons, images
├── modules/                # Python modules to load
├── src/                    # Source code
│   ├── state/              # Data handling
│   ├── ui/                 # User interface
│   ├── main.rs             # Bin entrypoint
│   ├── app.rs              # App root
│   └── utils.rs            # Helper functions
├── storage/                # Cache and default output
├── cargo.toml              # Project metadata
└── README.md               # Documentation
```

# 💾 Save File Format

**IN DEVELOPPEMENT**

# 🛠️ Python Module Setup

**IN DEVELOPPEMENT**
