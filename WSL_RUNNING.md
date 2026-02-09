# StreamMax - Running in WSL

## ✅ Rust is Installed!

I can see from your screenshot that Rust is successfully installed in WSL:
```
cargo 1.83.0 (0b8339c35 2025-12-15)
```

## 🚀 How to Run StreamMax in WSL

### Option 1: Direct WSL Terminal (Recommended)

Open a WSL terminal directly (not through PowerShell):

1. **Open WSL Ubuntu** from Start Menu, or:
   ```powershell
   wsl
   ```

2. **Navigate to project:**
   ```bash
   cd "/mnt/f/Software Developement/Web Developement/Livesportdev/streammax"
   ```

3. **Make sure Rust is in PATH:**
   ```bash
   source $HOME/.cargo/env
   ```

4. **Install build dependencies (one time):**
   ```bash
   sudo apt update
   sudo apt install -y build-essential pkg-config libssl-dev
   ```

5. **Build the project:**
   ```bash
   cargo build
   ```

6. **Run the server:**
   ```bash
   cargo run
   ```

### Option 2: From PowerShell with WSL Command

If you want to run from PowerShell:

```powershell
wsl bash -c "source ~/.cargo/env && cd '/mnt/f/Software Developement/Web Developement/Livesportdev/streammax' && cargo run"
```

### Option 3: Add Cargo to WSL Profile (Permanent Fix)

To make cargo available in all WSL sessions:

```bash
# Open WSL
wsl

# Add to bash profile
echo 'source $HOME/.cargo/env' >> ~/.bashrc

# Reload profile
source ~/.bashrc

# Now cargo will work in all new sessions
cargo --version
```

## ⚠️ Performance Note

You're running from `/mnt/f/` (Windows filesystem). This works but is slower. For better performance, consider copying the project to WSL's native filesystem:

```bash
# Copy to WSL home directory
mkdir -p ~/projects
cp -r "/mnt/f/Software Developement/Web Developement/Livesportdev/streammax" ~/projects/

# Navigate to it
cd ~/projects/streammax

# Build and run
cargo build
cargo run
```

## 🎯 Quick Start Commands

```bash
# 1. Open WSL
wsl

# 2. Load Rust environment
source ~/.cargo/env

# 3. Go to project
cd "/mnt/f/Software Developement/Web Developement/Livesportdev/streammax"

# 4. Install dependencies (first time only)
sudo apt install -y build-essential pkg-config libssl-dev

# 5. Run the project
cargo run
```

## 🌐 Access the App

Once running, open your browser to:
- http://localhost:3000

The server will be accessible from both WSL and Windows!

## 🐛 Troubleshooting

### "cargo: command not found"

**Solution**: Load the Rust environment:
```bash
source ~/.cargo/env
```

Or add permanently:
```bash
echo 'source $HOME/.cargo/env' >> ~/.bashrc
source ~/.bashrc
```

### Build errors about missing libraries

**Solution**: Install build dependencies:
```bash
sudo apt update
sudo apt install -y build-essential pkg-config libssl-dev
```

### Slow compilation

**Solution**: You're on Windows filesystem. Copy to WSL:
```bash
cp -r "/mnt/f/Software Developement/Web Developement/Livesportdev/streammax" ~/projects/
cd ~/projects/streammax
```

---

**Ready to run?** Open WSL and execute:
```bash
source ~/.cargo/env && cd "/mnt/f/Software Developement/Web Developement/Livesportdev/streammax" && cargo run
```
