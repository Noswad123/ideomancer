import { mount } from 'svelte';
import './style.css';

const target = document.getElementById('app')!;
if (window.location.pathname === '/presentation' || window.location.pathname === '/presentation/') {
  const { default: Presentation } = await import('../../demo/presentation/Presentation.svelte');
  mount(Presentation, { target });
} else {
  const { default: App } = await import('./App.svelte');
  mount(App, { target });
}
