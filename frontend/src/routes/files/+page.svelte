<script lang="ts">
	import { onMount } from 'svelte';
	import { fetchFind, type FindResult } from '$lib/api/client';

	let results: FindResult[] = $state([]);
	let error: string | null = $state(null);
	let loading = $state(false);
	let patternInput = $state('');
	let pathInput = $state('.');
	let selected: FindResult | null = $state(null);

	function formatBytes(bytes: number): string {
		if (bytes === 0) return '0 B';
		if (bytes < 0) return '--';
		const units = ['B', 'KB', 'MB', 'GB', 'TB'];
		const i = Math.floor(Math.log(bytes) / Math.log(1024));
		return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${units[i]}`;
	}

	async function doSearch() {
		loading = true;
		error = null;
		selected = null;
		try {
			results = await fetchFind(
				pathInput,
				patternInput || undefined
			);
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to search files';
		} finally {
			loading = false;
		}
	}

	function handleSubmit(e: Event) {
		e.preventDefault();
		doSearch();
	}

	function selectFile(file: FindResult) {
		selected = file;
	}

	function basename(path: string): string {
		return path.split('/').pop() || path;
	}

	function dirname(path: string): string {
		const parts = path.split('/');
		parts.pop();
		return parts.join('/') || '.';
	}

	onMount(() => {
		doSearch();
	});
</script>

<div class="space-y-6">
	<h1 class="text-2xl font-semibold">Files</h1>

	<!-- Search controls -->
	<form onsubmit={handleSubmit} class="flex gap-2">
		<input
			type="text"
			bind:value={pathInput}
			placeholder="Search path..."
			class="w-48 rounded-lg border border-gray-700 bg-gray-800 px-4 py-2 text-sm text-gray-100 placeholder-gray-500 focus:border-blue-500 focus:outline-none"
		/>
		<input
			type="text"
			bind:value={patternInput}
			placeholder="Pattern (e.g. *.rs)"
			class="flex-1 rounded-lg border border-gray-700 bg-gray-800 px-4 py-2 text-sm text-gray-100 placeholder-gray-500 focus:border-blue-500 focus:outline-none"
		/>
		<button
			type="submit"
			disabled={loading}
			class="rounded-lg bg-blue-600 px-4 py-2 text-sm font-medium hover:bg-blue-700 disabled:opacity-50"
		>
			{#if loading}
				<span class="flex items-center gap-2">
					<svg class="h-4 w-4 animate-spin" viewBox="0 0 24 24" fill="none">
						<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
						<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z"></path>
					</svg>
					Searching...
				</span>
			{:else}
				Find
			{/if}
		</button>
	</form>

	{#if error}
		<div class="rounded-lg border border-red-800 bg-red-950 p-4 text-red-300">
			<p class="font-medium">Error</p>
			<p class="mt-1 text-sm">{error}</p>
		</div>
	{/if}

	<div class="grid gap-4 lg:grid-cols-3">
		<!-- File list -->
		<div class="lg:col-span-2">
			<div class="rounded-lg bg-gray-800">
				{#if loading}
					<div class="flex items-center justify-center gap-3 py-12">
						<svg class="h-5 w-5 animate-spin text-blue-400" viewBox="0 0 24 24" fill="none">
							<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
							<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z"></path>
						</svg>
						<span class="text-gray-400">Searching files...</span>
					</div>
				{:else if results.length > 0}
					<div class="max-h-[70vh] overflow-y-auto">
						<table class="w-full text-sm">
							<thead class="sticky top-0 bg-gray-800">
								<tr class="border-b border-gray-700 text-left text-xs uppercase tracking-wider text-gray-500">
									<th class="px-4 py-3">Name</th>
									<th class="px-4 py-3">Path</th>
									<th class="px-4 py-3 w-24 text-right">Size</th>
									<th class="px-4 py-3 w-16">Type</th>
								</tr>
							</thead>
							<tbody>
								{#each results as file, i}
									<tr
										class="cursor-pointer border-b border-gray-700/50 hover:bg-gray-700/30 {selected === file ? 'bg-blue-900/20 border-l-2 border-l-blue-500' : ''}"
										style="{i % 2 === 1 && selected !== file ? 'background-color: rgba(55, 65, 81, 0.15);' : ''}"
										onclick={() => selectFile(file)}
									>
										<td class="px-4 py-1.5">
											<span class={file.is_dir ? 'text-blue-400' : file.is_symlink ? 'text-purple-400' : 'text-gray-300'}>
												{basename(file.path)}{file.is_dir ? '/' : ''}
											</span>
										</td>
										<td class="px-4 py-1.5 font-mono text-xs text-gray-500 max-w-xs truncate">
											{dirname(file.path)}
										</td>
										<td class="px-4 py-1.5 text-right font-mono text-xs text-gray-400">
											{#if file.size != null}
												{file.is_dir ? '--' : formatBytes(file.size)}
											{:else}
												--
											{/if}
										</td>
										<td class="px-4 py-1.5 text-xs text-gray-500">
											{file.is_dir ? 'dir' : file.is_symlink ? 'link' : 'file'}
										</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
					<div class="border-t border-gray-700 px-4 py-2 text-xs text-gray-500">
						{results.length} result{results.length !== 1 ? 's' : ''}
					</div>
				{:else}
					<div class="p-8 text-center text-gray-500">No files found</div>
				{/if}
			</div>
		</div>

		<!-- Detail panel -->
		<div>
			{#if selected}
				<div class="rounded-lg bg-gray-800 p-4">
					<h3 class="mb-3 text-sm font-medium uppercase tracking-wider text-gray-400">Details</h3>
					<dl class="space-y-3 text-sm">
						<div>
							<dt class="text-xs text-gray-500">Name</dt>
							<dd class="mt-0.5 font-mono">{basename(selected.path)}</dd>
						</div>
						<div>
							<dt class="text-xs text-gray-500">Full Path</dt>
							<dd class="mt-0.5 break-all font-mono text-xs text-gray-300">{selected.path}</dd>
						</div>
						<div>
							<dt class="text-xs text-gray-500">Type</dt>
							<dd class="mt-0.5">
								{#if selected.is_dir}
									Directory
								{:else if selected.is_symlink}
									Symbolic Link
								{:else}
									File
								{/if}
							</dd>
						</div>
						{#if selected.size != null && !selected.is_dir}
							<div>
								<dt class="text-xs text-gray-500">Size</dt>
								<dd class="mt-0.5 font-mono">{formatBytes(selected.size)}</dd>
							</div>
						{/if}
						<div>
							<dt class="text-xs text-gray-500">Depth</dt>
							<dd class="mt-0.5">{selected.depth}</dd>
						</div>
					</dl>
				</div>
			{:else}
				<div class="rounded-lg bg-gray-800 p-8 text-center text-sm text-gray-500">
					Select a file to view details
				</div>
			{/if}
		</div>
	</div>
</div>
