# StreamMax - Quick Start Guide

## Prerequisites Check

Before starting, verify you have Rust installed:

```powershell
cargo --version
rustc --version
```

If not installed, see [SETUP_INSTRUCTIONS.md](../SETUP_INSTRUCTIONS.md)

## 1. Initial Setup (One Time)

```powershell
# Navigate to project
cd "f:\Software Developement\Web Developement\Livesportdev\streammax"

# Copy environment configuration
cp .env.example .env

# (Optional) Edit .env to customize settings
# notepad .env
```

## 2. Build the Project

```powershell
# First build (takes 5-10 minutes)
cargo build

# Or build in release mode (optimized, slower compile)
cargo build --release
```

## 3. Run the Server

```powershell
# Development mode (with debug info)
cargo run

# Or release mode (faster runtime)
cargo run --release
```

Expected output:
```
🚀 Starting StreamMax...
📋 Configuration loaded
   Brand: OpenSports
   Server: 127.0.0.1:3000
💾 Initializing database...
✅ Database ready
🌐 Starting web server...
🚀 Server listening on http://127.0.0.1:3000
```

## 4. Test the Application

Open your browser to:
- **Frontend**: http://localhost:3000
- **Health Check**: http://localhost:3000/api/health
- **Events API**: http://localhost:3000/api/events

Or use PowerShell:
```powershell
# Test health endpoint
Invoke-RestMethod http://localhost:3000/api/health

# Test events endpoint
Invoke-RestMethod http://localhost:3000/api/events
```

## 5. Development Workflow

### Auto-Reload on File Changes

```powershell
# Install cargo-watch (one time)
cargo install cargo-watch

# Run with auto-reload
cargo watch -x run
```

### Code Quality

```powershell
# Format code
cargo fmt

# Run linter
cargo clippy

# Run tests
cargo test
```

## Common Commands

| Command | Description |
|---------|-------------|
| `cargo run` | Build and run (development) |
| `cargo run --release` | Build and run (optimized) |
| `cargo build` | Build only |
| `cargo test` | Run tests |
| `cargo fmt` | Format code |
| `cargo clippy` | Lint code |
| `cargo clean` | Clean build artifacts |
| `cargo watch -x run` | Auto-reload on changes |

## Troubleshooting

### Build Errors

**Problem**: Compilation errors

**Solution**: 
```powershell
# Clean and rebuild
cargo clean
cargo build
```

### Port Already in Use

**Problem**: `Address already in use`

**Solution**: Change port in `.env`:
```
SERVER_PORT=3001
```

### Database Errors

**Problem**: Database migration errors

**Solution**:
```powershell
# Delete database and restart
rm data\streammax.db
cargo run
```

## Environment Variables

Edit `.env` to customize:

```env
# Server
SERVER_HOST=127.0.0.1
SERVER_PORT=3000

# Database
DATABASE_URL=sqlite:./data/streammax.db

# Brand
DEFAULT_BRAND=opensports

# Logging
RUST_LOG=info  # Options: error, warn, info, debug, trace
```

## Changing Brands

To switch to a different brand:

```powershell
# Edit .env
notepad .env

# Change DEFAULT_BRAND to:
# - opensports
# - openmovies (when created)
# - opentv (when created)

# Restart server
cargo run
```

## Next Steps

1. ✅ Install Rust
2. ✅ Build and run StreamMax
3. ⏳ Port scrapers from Betmax
4. ⏳ Build frontend UI
5. ⏳ Create additional brands

## Need Help?

- Check [README.md](README.md) for project overview
- See [walkthrough.md](../brain/walkthrough.md) for detailed architecture
- Review [implementation_plan.md](../brain/implementation_plan.md) for roadmap

---

**Ready to start?** Run `cargo run` and visit http://localhost:3000 🚀
