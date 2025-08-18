# 🚀 Tauri LibNode - The Electron Migration Bridge

[![Tauri](https://img.shields.io/badge/Tauri-2.0-blue.svg)](https://tauri.app/)
[![Node.js](https://img.shields.io/badge/Node.js-Embedded-green.svg)](https://nodejs.org/)
[![React](https://img.shields.io/badge/React-18-blue.svg)](https://reactjs.org/)
[![TypeScript](https://img.shields.io/badge/TypeScript-5.6-blue.svg)](https://www.typescriptlang.org/)

**An experimental approach to bridging Electron and Tauri** - A prototype exploring how to embed Node.js runtime in Tauri applications to ease migration from Electron codebases.

> ⚠️ **This is a prototype/proof-of-concept project** - Not ready for production use. See [Current Status](#-current-status) for details.

---

## 🎯 Why Tauri LibNode?

### The Electron Migration Problem

Large Electron applications face a common dilemma:
- **Performance**: Electron apps consume significant memory and CPU
- **Security**: Running Node.js in the renderer process creates security vulnerabilities  
- **Bundle Size**: Chromium + Node.js = large distribution packages
- **Migration Complexity**: Rewriting years of Node.js business logic is not feasible

### Our Vision: Progressive Migration

Tauri LibNode aims to bridge this gap by **embedding a Node.js runtime directly into Tauri**. The goal is to eventually allow teams to:

🎯 **Keep existing Node.js codebase** while gaining Tauri's performance benefits  
🎯 **Migrate incrementally** - move features to Rust gradually, not all at once  
🎯 **Maintain compatibility** with existing npm packages and business logic  
🎯 **Reduce bundle size** significantly compared to Electron  
🎯 **Improve security** through Tauri's sandboxed architecture  
🎯 **Boost performance** with Rust's speed and efficiency  

---

## 🚧 Current Status

**This project is in early prototype stage.** Here's what works and what doesn't:

### ✅ What's Working
- Basic Node.js runtime embedding via [edon](https://crates.io/crates/edon)
- Simple string-based communication between Rust and Node.js
- React frontend communicating with Tauri backend
- Basic proof-of-concept for the architecture

### 🚫 Current Limitations
- **IPC is primitive** - only supports simple string messages
- **No Electron API compatibility** - requires complete rewrite of IPC calls
- **No binary data support** - can't handle files, images, or large objects
- **Poor error handling** - prone to crashes and silent failures
- **No testing framework** - untested and unstable
- **Security concerns** - direct eval() usage, no input validation
- **Performance unknown** - no benchmarks or optimization

### 🎯 Next Major Milestones
1. **Robust IPC System** - JSON-based messaging with error handling
2. **Electron API Compatibility Layer** - drop-in replacements for common Electron APIs
3. **Binary Data Handling** - support for files, images, and large payloads
4. **Error Recovery** - graceful handling of Node.js crashes
5. **Security Hardening** - input validation and secure communication
6. **Testing & Benchmarking** - comprehensive test suite and performance metrics

---

## 🏗️ Target Architecture

```mermaid
graph TB
    subgraph "Frontend Layer"
        React[React/TypeScript UI]
        Vite[Vite Dev Server]
    end
    
    subgraph "Tauri Runtime"
        TauriCore[Tauri Core]
        RustBackend[Rust Backend]
        NodeRuntime[Embedded Node.js]
    end
    
    subgraph "Legacy Node.js"
        NodeModules[Existing Node.js Modules]
        NPMPackages[NPM Dependencies]
        BusinessLogic[Business Logic]
    end
    
    React -->|IPC/Events| TauriCore
    TauriCore --> RustBackend
    RustBackend -->|edon| NodeRuntime
    NodeRuntime --> NodeModules
    NodeModules --> NPMPackages
    NodeModules --> BusinessLogic
```

### Key Components

- **Frontend**: React + TypeScript (your existing UI with minimal changes)
- **Tauri Core**: Secure IPC layer and window management
- **Rust Backend**: High-performance system integration
- **Embedded Node.js**: Your existing Node.js codebase runs natively
- **Bridge Layer**: Seamless communication between all layers

---

## 🚀 Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) (v16 or higher)
- [Rust](https://rustup.rs/) (latest stable)
- [Bun](https://bun.sh/) (recommended) or npm/yarn

### Quick Start (Prototype)

> ⚠️ **Warning**: This is experimental software. Expect crashes and incomplete functionality.

```bash
# Clone the repository
git clone https://github.com/karmakarmeghdip/tauri-libnode.git
cd tauri-libnode

# Install dependencies
bun install

# Start development server (may crash)
bun run tauri dev
```

**What you'll see:**
- A basic React UI with a button
- Clicking the button sends a message to Node.js
- Node.js logs the message (check console)
- Very basic proof that the integration works

### Project Structure

```
tauri-libnode/
├── src/                    # React frontend
├── src-node/              # Node.js runtime code
│   ├── index.ts          # Node.js entry point
│   └── global.d.ts       # TypeScript declarations
├── src-tauri/            # Tauri backend
│   ├── src/
│   │   ├── lib.rs       # Main Tauri application
│   │   └── node.rs      # Node.js runtime integration
│   └── lib/             # Node.js binaries
└── package.json          # Frontend dependencies
```

---

## �️ Development Roadmap

### Phase 1: Core IPC System (Current Focus)
- [ ] **JSON-based messaging** - replace string-only communication
- [ ] **Error handling** - graceful failures instead of crashes  
- [ ] **Message queuing** - handle high-frequency communication
- [ ] **Binary data support** - files, images, buffers
- [ ] **Bidirectional events** - Node.js → Frontend communication

### Phase 2: Electron API Compatibility
- [ ] **ipcMain/ipcRenderer equivalents** - familiar API surface
- [ ] **File system operations** - dialog boxes, file access
- [ ] **System integration** - notifications, clipboard, etc.
- [ ] **Window management** - multiple windows, dialogs
- [ ] **Menu and tray** - native OS integration

### Phase 3: Production Readiness
- [ ] **Comprehensive testing** - unit, integration, e2e tests
- [ ] **Performance benchmarking** - memory, CPU, startup time
- [ ] **Error recovery** - Node.js crash handling
- [ ] **Security audit** - input validation, sandboxing
- [ ] **Documentation** - migration guides, API reference

### Phase 4: Developer Experience
- [ ] **CLI migration tools** - automated code conversion
- [ ] **Hot reload** - faster development cycle
- [ ] **Debug tools** - inspect communication, performance
- [ ] **Plugin system** - extensible architecture
- [ ] **Real-world case studies** - actual migration examples

---

## � Expected Performance Benefits

> ⚠️ **These are theoretical projections** - no benchmarking has been done yet.

### Current State vs. Target Goals

| Metric | Electron | Current Prototype | Target Goal |
|--------|----------|------------------|-------------|
| **Memory** | 150-300MB | Unknown | 30-60MB |
| **Bundle Size** | 100-200MB | ~50MB | 20-40MB |
| **Startup Time** | 2-5 seconds | Unknown | 0.5-1.5s |
| **Stability** | Production | Crashes often | Production |
| **API Coverage** | 100% | <5% | 80%+ |

**Note**: Performance claims are estimates based on Tauri's general advantages over Electron. Actual results will vary and need to be measured.

---

## 🔧 API Examples

### Electron vs Tauri LibNode

#### Electron (Before)
```javascript
// Main process
const { ipcMain } = require('electron');
ipcMain.handle('get-user-data', async () => {
  return await getUserFromDatabase();
});

// Renderer process  
const { ipcRenderer } = require('electron');
const userData = await ipcRenderer.invoke('get-user-data');
```

#### Tauri LibNode (Current Prototype)
```typescript
// src-node/index.ts - VERY BASIC, needs major improvements
globalThis.handleEvt = (id: number, payload: string) => {
  console.log(`Got: ${payload}`); // Only logging for now
  // TODO: No response mechanism yet
  // TODO: No error handling
  // TODO: No JSON/object support
};

// React component - primitive communication
import { invoke } from '@tauri-apps/api/core';
// Only sends strings, no response handling
await invoke('emit_event', { id: 1, payload: 'hello' });
```

#### Tauri LibNode (Planned API)
```typescript
// Future API (not implemented yet)
const userData = await tauriNode.invoke('get-user-data', { userId: 123 });
// This would be compatible with Electron's ipcRenderer.invoke()
```

---

## 🛡️ Security Advantages

| Feature | Electron | Tauri LibNode |
|---------|----------|---------------|
| **Node.js in Renderer** | ❌ Direct access (risky) | ✅ Sandboxed runtime |
| **Process Isolation** | ⚠️ Limited | ✅ Full isolation |
| **Code Signing** | ⚠️ Optional | ✅ Built-in |
| **Permission System** | ❌ None | ✅ Granular permissions |
| **Update Security** | ⚠️ Manual validation | ✅ Cryptographic signatures |

---

## 🧪 Current Testing Status

> ❌ **No comprehensive testing exists yet** - this is a major gap that needs addressing.

### What We Need to Build
```bash
# These scripts don't exist yet but should be created:

# Performance benchmarking
npm run benchmark:memory     # TODO: Implement
npm run benchmark:startup    # TODO: Implement 
npm run analyze:bundle       # TODO: Implement

# Functionality testing
npm run test:node-compat     # TODO: Test npm package compatibility
npm run test:ipc             # TODO: Test communication reliability
npm run test:crash-recovery  # TODO: Handle Node.js crashes
npm run test:security        # TODO: Input validation tests
```

### Manual Testing (Current)
```bash
# What you can test manually right now:
1. Start the app: bun run tauri dev
2. Click the button in the UI
3. Check console for Node.js log output
4. Expect crashes and weird behavior
```

---

## 🤝 Contributing

We welcome contributions from the community! This project aims to make Tauri adoption easier for teams with existing Electron applications.

### Development Setup

```bash
# Fork and clone the repository
git clone https://github.com/yourusername/tauri-libnode.git

# Install dependencies
bun install

# Start development
bun run tauri dev

# Run tests
cargo test
npm run test
```

### Immediate Priorities

- [ ] **Fix basic stability** - stop the crashes
- [ ] **JSON message support** - move beyond string-only IPC  
- [ ] **Electron IPC compatibility** - `ipcMain`/`ipcRenderer` equivalents
- [ ] **Binary data handling** - files, images, large objects
- [ ] **Error handling** - graceful failures and recovery
- [ ] **Basic test suite** - prevent regressions
- [ ] **Security review** - fix the `eval()` usage and validate inputs

### Future Goals (After Core Stability)

- [ ] **Plugin System** for common Electron APIs
- [ ] **Migration Tools** for automated code conversion  
- [ ] **Performance Profiler** integration
- [ ] **Hot Module Replacement** for Node.js code
- [ ] **Production deployment** guides and examples

---

## 📚 Resources

### Documentation
- [Tauri Documentation](https://tauri.app/v1/guides/)
- [Node.js API Reference](https://nodejs.org/api/)
- [Migration Guide](./docs/migration-guide.md)

### Community
- [Discord Server](https://discord.gg/tauri) - Tauri community
- [GitHub Discussions](https://github.com/karmakarmeghdip/tauri-libnode/discussions)
- [Stack Overflow](https://stackoverflow.com/questions/tagged/tauri)

### Case Studies
- _No real case studies exist yet - this is still a prototype_
- _Looking for early adopters willing to experiment and provide feedback_

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

## 🙏 Acknowledgments

- **Tauri Team** for creating an amazing framework
- **Node.js Community** for the robust ecosystem  
- **edon Library** for making Node.js embedding possible
- **Early Adopters** who helped test and refine this approach

---

<div align="center">

**Interested in the vision? Help us build it!**

[⭐ Star this repo](https://github.com/karmakarmeghdip/tauri-libnode) • [� Report issues](https://github.com/karmakarmeghdip/tauri-libnode/issues) • [💬 Share feedback](https://github.com/karmakarmeghdip/tauri-libnode/discussions)

**This project needs contributors!** If you're interested in Electron alternatives and have Rust/Node.js experience, we'd love your help making this vision a reality.

</div>
