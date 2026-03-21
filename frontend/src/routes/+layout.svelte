<script lang="ts">
	import '../app.css';
	import { page } from '$app/stores';

	let { children } = $props();

	const navItems = [
		{ href: '/', label: 'Dashboard', icon: '~' },
		{ href: '/files', label: 'Files', icon: '#' },
		{ href: '/usage', label: 'Usage', icon: '%' },
		{ href: '/system', label: 'System', icon: '*' }
	];

	function isActive(href: string, pathname: string): boolean {
		if (href === '/') return pathname === '/';
		return pathname === href || pathname.startsWith(href + '/');
	}
</script>

<div class="flex h-screen bg-gray-950 text-gray-100">
	<!-- Sidebar -->
	<nav class="flex w-56 flex-col border-r border-gray-800 bg-gray-900">
		<div class="flex h-14 items-center border-b border-gray-800 px-4">
			<span class="text-lg font-semibold tracking-tight">fs</span>
			<span class="ml-1 text-sm text-gray-500">dashboard</span>
		</div>
		<div class="flex flex-1 flex-col gap-1 p-3">
			{#each navItems as item}
				{@const active = isActive(item.href, $page.url.pathname)}
				<a
					href={item.href}
					class="flex items-center gap-3 rounded-md px-3 py-2 text-sm transition-colors {active ? 'bg-gray-800 text-gray-100 font-medium' : 'text-gray-400 hover:bg-gray-800/60 hover:text-gray-200'}"
				>
					<span class="font-mono text-xs {active ? 'text-blue-400' : 'text-gray-600'}">{item.icon}</span>
					{item.label}
					{#if active}
						<span class="ml-auto h-1.5 w-1.5 rounded-full bg-blue-400"></span>
					{/if}
				</a>
			{/each}
		</div>
		<div class="border-t border-gray-800 p-3 text-xs text-gray-600">
			free-storage v0.1
		</div>
	</nav>

	<!-- Main content -->
	<main class="flex-1 overflow-y-auto p-6">
		{@render children()}
	</main>
</div>
