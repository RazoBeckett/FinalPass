import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import "./App.css";

interface Drive {
  device: string;
  name: string;
  size: string;
  is_removable: boolean;
}

interface EraseProgress {
  stage: string;
  progress: number;
  message: string;
  completed: boolean;
}

interface ErasureCertificate {
  id: string;
  device: string;
  timestamp: string;
  verification_hash: string;
  method: string;
  passes: number;
}

function App() {
  const [drives, setDrives] = useState<Drive[]>([]);
  const [selectedDrive, setSelectedDrive] = useState<string>("");
  const [isErasing, setIsErasing] = useState(false);
  const [progress, setProgress] = useState<EraseProgress | null>(null);
  const [certificate, setCertificate] = useState<ErasureCertificate | null>(null);
  const [verificationResult, setVerificationResult] = useState<string>("");
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    loadDrives();
    
    // Listen for progress updates
    const unlisten = listen<EraseProgress>("erase_progress", (event) => {
      setProgress(event.payload);
      if (event.payload.completed) {
        setIsErasing(false);
      }
    });

    return () => {
      unlisten.then(fn => fn());
    };
  }, []);

  async function loadDrives() {
    setLoading(true);
    try {
      const detectedDrives = await invoke<Drive[]>("detect_drives");
      setDrives(detectedDrives);
    } catch (error) {
      console.error("Failed to detect drives:", error);
      alert("Failed to detect drives: " + error);
    }
    setLoading(false);
  }

  async function startErase() {
    if (!selectedDrive) {
      alert("Please select a drive to erase");
      return;
    }

    if (!confirm(`⚠️ WARNING: This will permanently erase ${selectedDrive}. This action cannot be undone. Are you sure?`)) {
      return;
    }

    setIsErasing(true);
    setProgress(null);
    setCertificate(null);
    setVerificationResult("");

    try {
      const result = await invoke<ErasureCertificate>("demo_erase_drive", {
        device: selectedDrive
      });
      setCertificate(result);
    } catch (error) {
      console.error("Erase failed:", error);
      alert("Erase failed: " + error);
      setIsErasing(false);
    }
  }

  async function verifyErasure() {
    if (!selectedDrive) return;

    try {
      const result = await invoke<string>("verify_erasure", {
        device: selectedDrive
      });
      setVerificationResult(result);
    } catch (error) {
      console.error("Verification failed:", error);
      alert("Verification failed: " + error);
    }
  }

  async function generateCertificate() {
    if (!certificate) return;

    try {
      const result = await invoke<string>("generate_certificate", {
        certificate: certificate
      });
      alert("Certificate generated successfully!\n" + result);
    } catch (error) {
      console.error("Certificate generation failed:", error);
      alert("Certificate generation failed: " + error);
    }
  }

  return (
    <div className="app">
      <header className="app-header">
        <h1>🔒 FinalPass - Secure Drive Erasure</h1>
        <p>Military-grade secure data destruction tool</p>
      </header>

      <main className="main-content">
        {/* Drive Selection */}
        <section className="section">
          <h2>📁 Detected Drives</h2>
          {loading ? (
            <p>Detecting drives...</p>
          ) : drives.length === 0 ? (
            <p>No drives detected. <button onClick={loadDrives}>Refresh</button></p>
          ) : (
            <div className="drive-list">
              {drives.map((drive) => (
                <div
                  key={drive.device}
                  className={`drive-item ${selectedDrive === drive.device ? "selected" : ""}`}
                  onClick={() => setSelectedDrive(drive.device)}
                >
                  <div className="drive-icon">
                    {drive.is_removable ? "💾" : "💿"}
                  </div>
                  <div className="drive-info">
                    <strong>{drive.name}</strong>
                    <div className="drive-details">
                      {drive.device} • {drive.size}
                      {drive.is_removable && <span className="removable-badge">USB</span>}
                    </div>
                  </div>
                </div>
              ))}
            </div>
          )}
          <button className="refresh-btn" onClick={loadDrives} disabled={loading || isErasing}>
            🔄 Refresh Drives
          </button>
        </section>

        {/* Erase Control */}
        <section className="section">
          <h2>🗑️ Secure Erasure</h2>
          <div className="erase-controls">
            <button
              className="erase-btn"
              onClick={startErase}
              disabled={!selectedDrive || isErasing}
            >
              {isErasing ? "🔄 Erasing..." : "🗑️ Start Secure Erase"}
            </button>
            
            {selectedDrive && (
              <div className="selected-drive-info">
                Selected: <strong>{selectedDrive}</strong>
              </div>
            )}
          </div>

          {/* Progress Display */}
          {progress && (
            <div className="progress-section">
              <h3>Progress: {progress.stage}</h3>
              <div className="progress-bar">
                <div 
                  className="progress-fill" 
                  style={{ width: `${progress.progress}%` }}
                ></div>
              </div>
              <p className="progress-message">{progress.message}</p>
              <div className="progress-text">{progress.progress}%</div>
            </div>
          )}
        </section>

        {/* Results */}
        {certificate && (
          <section className="section">
            <h2>✅ Erasure Complete</h2>
            <div className="certificate-info">
              <div className="cert-field">
                <strong>Certificate ID:</strong> {certificate.id}
              </div>
              <div className="cert-field">
                <strong>Device:</strong> {certificate.device}
              </div>
              <div className="cert-field">
                <strong>Timestamp:</strong> {new Date(certificate.timestamp).toLocaleString()}
              </div>
              <div className="cert-field">
                <strong>Method:</strong> {certificate.method}
              </div>
              <div className="cert-field">
                <strong>Verification Hash:</strong> 
                <code>{certificate.verification_hash}</code>
              </div>
            </div>
            
            <div className="result-actions">
              <button onClick={verifyErasure}>🔍 Verify Erasure</button>
              <button onClick={generateCertificate}>📄 Generate Certificate</button>
            </div>

            {verificationResult && (
              <div className="verification-result">
                <h3>Verification Result:</h3>
                <pre>{verificationResult}</pre>
              </div>
            )}
          </section>
        )}
      </main>

      <footer className="app-footer">
        <p>🔒 Demo Mode - Safe testing environment</p>
      </footer>
    </div>
  );
}

export default App;
