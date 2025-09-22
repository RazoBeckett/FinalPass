# FinalPass - Secure Drive Erasure Tool

**Demo Version - Safe Testing Environment**

A military-grade secure data destruction tool built with Tauri and Rust for cross-platform deployment.

## 🚀 Quick Start

### Development
```bash
# Install dependencies
pnpm install

# Run in development mode
pnpm tauri dev
```

### Build
```bash
# Build for production
pnpm build
pnpm tauri build
```

## 🎯 Demo Features

### ✅ Completed for Demo
1. **Cross-Platform Drive Detection**
   - Linux: Uses `lsblk` to detect block devices
   - Windows: Uses `wmic diskdrive` for drive enumeration
   - Safety filtering (USB/removable devices only in demo mode)

2. **Professional UI**
   - Modern, intuitive interface
   - Real-time progress tracking with animated progress bars
   - Drive selection with visual feedback
   - Responsive design

3. **Demo-Safe Erasure**
   - Creates test files instead of actual device erasure
   - Simulates DoD 5220.22-M erasure pattern
   - Multi-stage process with progress reporting
   - Safety checks to prevent accidental erasure

4. **Verification System**
   - Sector reading verification
   - Hex dump display of erased data
   - Hash-based verification

5. **Certificate Generation**
   - JSON certificate with complete metadata
   - PDF certificate for compliance
   - Unique certificate IDs with timestamps

### 🎬 Demo Flow
1. **Launch** → Auto-detects available drives
2. **Select** → Choose target drive (USB/test only in demo)
3. **Erase** → Animated multi-stage secure erasure
4. **Verify** → Display hex dump of erased sectors
5. **Certify** → Generate JSON + PDF certificates

## 🔒 Safety Features
- **Demo Mode Only**: Only works with USB drives or test files
- **Confirmation Dialogs**: Multiple safety confirmations
- **Test Environment**: Creates temporary files instead of device access
- **Visual Indicators**: Clear demo mode indicators throughout UI

## 🏗️ Architecture

### Frontend (React + TypeScript)
- Modern React with hooks
- Real-time progress updates via Tauri events
- Professional CSS with animations
- Responsive design for various screen sizes

### Backend (Rust)
- Tauri commands for secure cross-platform operations
- Cross-platform drive detection
- Event-driven progress reporting
- Certificate generation with PDF support

## 📋 Demo Talking Points

1. **Professional UI** - Demonstrates production-ready interface design
2. **Cross-Platform** - Shows Linux/Windows compatibility
3. **Progress Tracking** - Real-time multi-stage process visualization  
4. **Safety First** - Demo mode prevents accidental data loss
5. **Compliance Ready** - Certificate generation for audit trails
6. **Extensible Architecture** - Clean separation for future ATA command integration

## 🔮 Production Roadmap
- ATA Secure Erase commands
- DoD 5220.22-M multi-pass implementation
- Hardware-level verification
- Enterprise compliance features
- Cryptographic certificate signing

---
**Demo Mode**: This version safely demonstrates core functionality without risking data loss.
