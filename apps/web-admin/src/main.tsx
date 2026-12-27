import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './pages/App';
import { installMockAdmin } from './lib/mockAdmin';
import './styles.css';

// Without a gateway to talk to, the sample shop stands in so the screens can be worked on
// and tested. A real deployment configures the gateway and never reaches this.
if (!window.__KOSH_ADMIN_API__) installMockAdmin();

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
