<script lang="ts">
	import { onMount } from 'svelte';
	import { fetchUsage, type DiskTree } from '$lib/api/client';

	let tree: DiskTree | null = $state(null);
	let error: string | null = $state(null);
	let loading = $state(false);
	let pathInput = $state('.');
	let currentPath = $state('.');

	function formatBytes(bytes: number): string {
		if (bytes === 0) return '0 B';
		const units = ['B', 'KB', 'MB', 'GB', 'TB'];
		const i = Math.floor(Math.log(bytes) / Math.log(1024));
		return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${units[i]}`;
	}

	async function loadUsage(path: string) {
		loading = true;
		error = null;
		try {
			tree = await fetchUsage(path, 3);
			currentPath = path;
			pathInput = path;
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load usage data';
		} finally {
			loading = false;
		}
	}

	function handleSubmit(e: Event) {
		e.preventDefault();
		loadUsage(pathInput);
	}

	function drillDown(path: string) {
		loadUsage(path);
	}

	onMount(() => {
		loadUsage('.');
	});
</script>

<div class="space-y-6">
	<h1 class="text-2xl font-semibold">Disk Usage</h1>

	<!-- Path input -->
	<form onsubmit={handleSubmit} class="flex gap-2">
		<input
			type="text"
			bind:value={pathInput}
			placeholder="Path to analyze..."
			class="flex-1 rounded-lg border border-gray-700 bg-gray-800 px-4 py-2 text-sm text-gray-100 placeholder-gray-500 focus:border-blue-500 focus:outline-none"
		/>
		<button
			type="submit"
			disabled={loading}
			class="rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium hover:bg-blue-700 disabled:opacity-50"
		>
			{loading ? 'Loading...' : 'Analyze'}
		</button>
	</form>

	{#if error}
		<div class="rounded-lg border border-red-800 bg-red-950 p-4 text-red-300">
			{error}
		</div>
	{/if}

	{#if tree}
		<div class="rounded-lg bg-gray-800 p-4">
			<div class="mb-3 flex items-center justify-between">
				<span class="font-mono text-sm text-gray-400">{currentPath}</span>
				<span class="text-sm font-medium">{formatBytes(tree.size)} total</span>
			</div>

			{#snippet treeNode(node: DiskTree, parentSize: number, depth: number)}
				{@const pct = parentSize > 0 ? (node.size / parentSize) * 100 : 0}
				{@const isDir = node.children.length > 0}
				<div style="padding-left: {depth * 16}px" class="group">
					<div class="flex items-center gap-2 rounded px-2 py-1 hover:bg-gray-700/50">
						<!-- Name -->
						{#if isDir}
							<button
								onclick={() => drillDown(node.path)}
								class="flex-shrink-0 text-sm text-blue-400 hover:text-blue-300 hover:underline text-left"
							>
								{node.name}/
							</button>
						{:else}
							<span class="flex-shrink-0 text-sm text-gray-300">{node.name}</span>
						{/if}

						<!-- Size bar -->
						<div class="mx-2 h-2 flex-1 rounded-full bg-gray-700">
							<div
								class="h-2 rounded-full"
								class:bg-blue-500={pct < 50}
								class:bg-yellow-500={pct >= 50 && pct < 80}
								class:bg-red-500={pct >= 80}
								style="width: {Math.max(pct, 0.5)}%"
							></div>
						</div>

						<!-- Size text -->
						<span class="flex-shrink-0 text-right font-mono text-xs text-gray-400 w-20">
							{formatBytes(node.size)}
						</span>
						<span class="flex-shrink-0 text-right font-mono text-xs text-gray-600 w-12">
							{pct.toFixed(0)}%
						</span>
					</div>

					<!-- Children -->
					{#if node.children.length > 0}
						{#each node.children.toSorted((a, b) => b.size - a.size) as child}
							{@render treeNode(child, node.size, depth + 1)}
						{/each}
					{/if}
				</div>
			{/snippet}

			{#each tree.children.toSorted((a, b) => b.size - a.size) as child}
				{@render treeNode(child, tree.size, 0)}
			{/each}
		</div>
	{:else if !error && !loading}
		<div class="text-gray-500">Loading usage data...</div>
	{/if}
</div>
