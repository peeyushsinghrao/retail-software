import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { Pos } from './pages/Pos';
import { installMockBackend } from './lib/mockBackend';
import './styles.css';

// Outside the desktop app there is no Rust side, so the browser mock stands in. The real
// build never reaches this branch because Tauri injects its bridge before the page loads.
if (!window.__TAURI__) installMockBackend();

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Pos />
  </StrictMode>,
);
