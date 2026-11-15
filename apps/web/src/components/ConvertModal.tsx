import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Check, FileSpreadsheet, FolderOpen, X } from 'lucide-react';
import { SessionSummary } from '@/types/telemetry';
import { telemetryClient } from '@/workers/telemetryClient';

export interface ConvertModalProps {
  isOpen: boolean;
  sessions: SessionSummary[];
  onClose: () => void;
}

type Source = 'loaded' | 'file';

const XLSX_MIME = 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet';

function downloadBytes(bytes: Uint8Array, fileName: string) {
  const url = URL.createObjectURL(new Blob([bytes as BlobPart], { type: XLSX_MIME }));
  const a = document.createElement('a');
  a.href = url;
  a.download = fileName;
  a.click();
  URL.revokeObjectURL(url);
}

/** Tools > Convert: TDMS -> XLSX from a loaded session or a newly opened file. */
export const ConvertModal: React.FC<ConvertModalProps> = ({ isOpen, sessions, onClose }) => {
  const tdmsSessions = useMemo(
    () => sessions.filter((s) => s.name.toLowerCase().endsWith('.tdms')),
    [sessions],
  );
  const [source, setSource] = useState<Source>('loaded');
  const [sessionId, setSessionId] = useState('');
  const [pickedFile, setPickedFile] = useState<File | null>(null);
  const [busy, setBusy] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [savedName, setSavedName] = useState<string | null>(null);
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    if (!isOpen) return;
    setSource(tdmsSessions.length > 0 ? 'loaded' : 'file');
    setSessionId(tdmsSessions[0]?.id ?? '');
    setPickedFile(null);
    setBusy(false);
    setErrorMsg(null);
    setSavedName(null);
    // Only reset when the dialog opens, not when sessions change while it is open
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [isOpen]);

  if (!isOpen) return null;

  const selectedSession = tdmsSessions.find((s) => s.id === sessionId) ?? null;
  const sourceName =
    source === 'loaded' ? (selectedSession?.name ?? null) : (pickedFile?.name ?? null);
  const outputName = sourceName ? `${sourceName.replace(/\.[^.]+$/, '')}.xlsx` : null;
  const canConvert = Boolean(outputName) && !busy;

  const handlePickFile = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = '';
    if (!file) return;
    setErrorMsg(null);
    setSavedName(null);
    if (!file.name.toLowerCase().endsWith('.tdms')) {
      setErrorMsg(`'${file.name}' is not a TDMS file.`);
      return;
    }
    setPickedFile(file);
    setSource('file');
  };

  const handleConvert = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!outputName) return;
    setBusy(true);
    setErrorMsg(null);
    setSavedName(null);
    try {
      const bytes =
        source === 'loaded'
          ? await telemetryClient.convertSessionToXlsx(sessionId)
          : await telemetryClient.convertTdmsToXlsx(pickedFile!);
      downloadBytes(bytes, outputName);
      setSavedName(outputName);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const optionRowStyle: React.CSSProperties = {
    display: 'flex',
    alignItems: 'center',
    gap: 8,
    fontSize: 13,
    cursor: 'pointer',
  };
  const controlStyle: React.CSSProperties = {
    backgroundColor: 'var(--bg-input)',
    border: '1px solid var(--border-strong)',
    borderRadius: 4,
    padding: '6px 8px',
    color: 'var(--text-primary)',
    fontSize: 13,
    minWidth: 0,
  };
  const buttonStyle: React.CSSProperties = {
    display: 'inline-flex',
    alignItems: 'center',
    gap: 6,
    padding: '6px 14px',
    borderRadius: 4,
    border: '1px solid var(--border-strong)',
    backgroundColor: 'var(--bg-button)',
    color: 'var(--text-primary)',
    fontSize: 13,
    cursor: 'pointer',
  };

  return (
    <div
      style={{
        position: 'fixed',
        inset: 0,
        zIndex: 1000,
        backgroundColor: 'rgba(0, 0, 0, 0.6)',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        padding: 16,
      }}
      onClick={busy ? undefined : onClose}
    >
      <form
        onSubmit={(e) => void handleConvert(e)}
        onClick={(e) => e.stopPropagation()}
        style={{
          backgroundColor: 'var(--bg-panel)',
          border: '1px solid var(--border-strong)',
          borderRadius: 8,
          width: '100%',
          maxWidth: 520,
          maxHeight: '85vh',
          display: 'flex',
          flexDirection: 'column',
          color: 'var(--text-primary)',
          boxShadow: '0 12px 32px rgba(0, 0, 0, 0.45)',
        }}
      >
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            padding: '12px 16px',
            borderBottom: '1px solid var(--border-subtle)',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontWeight: 600, color: 'var(--text-strong)' }}>
            <FileSpreadsheet size={16} style={{ color: 'var(--accent)' }} />
            <span>Convert TDMS to Excel</span>
          </div>
          <button
            type="button"
            onClick={onClose}
            disabled={busy}
            aria-label="Close"
            style={{
              background: 'transparent',
              border: 'none',
              color: 'var(--text-muted)',
              cursor: busy ? 'default' : 'pointer',
              padding: 4,
              display: 'flex',
              alignItems: 'center',
            }}
          >
            <X size={18} />
          </button>
        </div>

        <input
          ref={fileInputRef}
          type="file"
          accept=".tdms"
          onChange={handlePickFile}
          style={{ display: 'none' }}
        />

        <div style={{ padding: 16, display: 'flex', flexDirection: 'column', gap: 14, overflowY: 'auto' }}>
          <fieldset style={{ border: 'none', margin: 0, padding: 0, display: 'flex', flexDirection: 'column', gap: 10 }}>
            <legend style={{ fontSize: 11, fontWeight: 600, color: 'var(--text-muted)', textTransform: 'uppercase', letterSpacing: '0.04em', marginBottom: 8, padding: 0 }}>
              Source
            </legend>

            <label style={{ ...optionRowStyle, opacity: tdmsSessions.length === 0 ? 0.5 : 1 }}>
              <input
                type="radio"
                name="convert-source"
                value="loaded"
                checked={source === 'loaded'}
                disabled={tdmsSessions.length === 0 || busy}
                onChange={() => setSource('loaded')}
                style={{ accentColor: 'var(--accent)', margin: 0 }}
              />
              <span style={{ flexShrink: 0 }}>Loaded file</span>
              <select
                aria-label="Loaded TDMS file"
                value={sessionId}
                disabled={tdmsSessions.length === 0 || busy}
                onChange={(e) => {
                  setSessionId(e.target.value);
                  setSource('loaded');
                  setSavedName(null);
                }}
                style={{ ...controlStyle, flex: 1 }}
              >
                {tdmsSessions.length === 0 ? (
                  <option value="">No TDMS files loaded</option>
                ) : (
                  tdmsSessions.map((s) => (
                    <option key={s.id} value={s.id}>
                      {s.name}
                    </option>
                  ))
                )}
              </select>
            </label>

            <label style={optionRowStyle}>
              <input
                type="radio"
                name="convert-source"
                value="file"
                checked={source === 'file'}
                disabled={busy}
                onChange={() => setSource('file')}
                style={{ accentColor: 'var(--accent)', margin: 0 }}
              />
              <span style={{ flexShrink: 0 }}>Other file</span>
              <span
                title={pickedFile?.name}
                style={{
                  flex: 1,
                  minWidth: 0,
                  overflow: 'hidden',
                  textOverflow: 'ellipsis',
                  whiteSpace: 'nowrap',
                  color: pickedFile ? 'var(--text-primary)' : 'var(--text-muted)',
                }}
              >
                {pickedFile?.name ?? 'No file chosen'}
              </span>
              <button
                type="button"
                disabled={busy}
                onClick={() => fileInputRef.current?.click()}
                style={buttonStyle}
              >
                <FolderOpen size={14} />
                Open...
              </button>
            </label>
          </fieldset>

          <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>
            {outputName ? (
              <>
                Output: <span style={{ color: 'var(--text-primary)' }}>{outputName}</span>. Each
                channel becomes a column with its name in the first row.
              </>
            ) : (
              'Choose a TDMS file to convert.'
            )}
          </div>

          {errorMsg && (
            <div
              role="alert"
              style={{
                padding: '8px 10px',
                borderRadius: 4,
                backgroundColor: 'var(--danger-bg)',
                color: 'var(--danger)',
                fontSize: 12,
              }}
            >
              {errorMsg}
            </div>
          )}
          {savedName && (
            <div
              role="status"
              style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12, color: 'var(--text-primary)' }}
            >
              <Check size={14} style={{ color: 'var(--accent)' }} />
              Saved {savedName}
            </div>
          )}
        </div>

        <div
          style={{
            padding: '10px 16px',
            borderTop: '1px solid var(--border-subtle)',
            display: 'flex',
            justifyContent: 'flex-end',
            gap: 8,
          }}
        >
          <button type="button" onClick={onClose} disabled={busy} style={buttonStyle}>
            {savedName ? 'Close' : 'Cancel'}
          </button>
          <button
            type="submit"
            disabled={!canConvert}
            style={{
              ...buttonStyle,
              border: '1px solid var(--accent-border)',
              backgroundColor: 'var(--accent)',
              color: 'var(--accent-text)',
              fontWeight: 600,
              cursor: canConvert ? 'pointer' : 'not-allowed',
              opacity: canConvert ? 1 : 0.5,
            }}
          >
            {busy ? 'Converting...' : 'Convert'}
          </button>
        </div>
      </form>
    </div>
  );
};
