import { mount } from 'svelte';
import Shell from './Shell.svelte';
import './styles.css';

const app = mount(Shell, { target: document.getElementById('app')! });

export default app;
