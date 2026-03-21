<script lang="ts">
	import {
		fetchSystem,
		fetchDisks,
		type SystemSnapshot,
		type MountInfo
	} from '$lib/api/client';

	let system: SystemSnapshot | null = $state(null);
	let disks: MountInfo[] | null = $state(null);
	let error: string | null = $state(null);
	let lastUpdate: Date | null = $state(null);

	function formatBytes(bytes: number): string {
		if (bytes === 0) return '0 B';
		const units = ['B', 'KB', 'MB', 'GB', 'TB'];
		const i = Math.floor(Math.log(bytes) / Math.log(1024));
		return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${units[i]}`;
	}

	function formatUptime(secs: number): string {
		const days = Math.floor(secs / 86400);
		const hours = Math.floor((secs % 86400) / 3600);
		const mins = Math.floor((secs % 3600) / 60);
		if (days > 0) return `${days}d ${hours}h ${mins}m`;
		if (hours > 0) return `${hours}h ${mins}m`;
		return `${mins}m`;
	}

	function cpuColor(pct: number): string {
		if (pct < 50) return 'bg-green-500';
		if (pct < 80) return 'bg-yellow-500';
		return 'bg-red-500';
	}

	function memColor(pct: number): string {
		if (pct < 60) return 'bg-green-500';
		if (pct < 85) return 'bg-yellow-500';
		return 'bg-red-500';
	}

	function diskColor(pct: number): string {
		if (pct < 70) return 'bg-green-500';
		if (pct < 90) return 'bg-yellow-500';
		return 'bg-red-500';
	}

	async function refresh() {
		try {
			[system, disks] = await Promise.all([fetchSystem(), fetchDisks()]);
			error = null;
			lastUpdate = new Date();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load system data';
		}
	}

	// Auto-refresh every 5 seconds using $effect
	$effect(() => {
		refresh();
		const interval = setInterval(refresh, 5000);
		return () => clearInterval(interval);
	});
</script>

<div class="space-y-6">
	<div class="flex items-center justify-between">
		<h1 class="text-2xl font-semibold">Dashboard</h1>
		{#if lastUpdate}
			<span class="text-xs text-gray-500">
				Updated {lastUpdate.toLocaleTimeString()}
			</span>
		{/if}
	</div>

	{#if error}
		<div class="rounded-lg border border-red-800 bg-red-950 p-4 text-red-300">
			<p class="font-medium">Connection Error</p>
			<p class="mt-1 text-sm">{error}</p>
		</div>
	{/if}

	{#if system}
		<!-- Header card -->
		<div class="rounded-lg bg-gray-800 p-4">
			<div class="flex items-center gap-6">
				<div>
					<div class="text-lg font-semibold">{system.hostname}</div>
					<div class="text-sm text-gray-400">{system.os} &middot; {system.kernel}</div>
				</div>
				<div class="ml-auto text-right">
					<div class="text-sm text-gray-400">Uptime</div>
					<div class="text-lg font-medium">{formatUptime(system.uptime)}</div>
				</div>
			</div>
		</div>

		<!-- CPU & Memory -->
		<div class="grid gap-4 sm:grid-cols-2">
			<!-- CPU -->
			<div class="rounded-lg bg-gray-800 p-4">
				<div class="mb-1 flex items-center justify-between">
					<span class="text-xs uppercase tracking-wider text-gray-500">CPU</span>
					<span class="text-sm font-medium">{system.cpu.total_usage.toFixed(1)}%</span>
				</div>
				<div class="text-xs text-gray-500 mb-2">{system.cpu.brand} &middot; {system.cpu.core_count} cores</div>
				<div class="h-3 w-full rounded-full bg-gray-700">
					<div
						class="h-3 rounded-full transition-all {cpuColor(system.cpu.total_usage)}"
						style="width: {Math.min(system.cpu.total_usage, 100)}%"
					></div>
				</div>
			</div>

			<!-- Memory -->
			<div class="rounded-lg bg-gray-800 p-4">
				<div class="mb-1 flex items-center justify-between">
					<span class="text-xs uppercase tracking-wider text-gray-500">Memory</span>
					<span class="text-sm font-medium">{system.memory.usage_percent.toFixed(1)}%</span>
				</div>
				<div class="text-xs text-gray-500 mb-2">
					{formatBytes(system.memory.used)} / {formatBytes(system.memory.total)}
				</div>
				<div class="h-3 w-full rounded-full bg-gray-700">
					<div
						class="h-3 rounded-full transition-all {memColor(system.memory.usage_percent)}"
						style="width: {Math.min(system.memory.usage_percent, 100)}%"
					></div>
				</div>
			</div>
		</div>
	{:else if !error}
		<div class="flex items-center gap-2 text-gray-500">
			<svg class="h-5 w-5 animate-spin" viewBox="0 0 24 24" fill="none">
				<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
				<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z"></path>
			</svg>
			Loading system info...
		</div>
	{/if}

	{#if disks}
		<div>
			<h2 class="mb-3 text-lg font-medium">Disks</h2>
			<div class="overflow-x-auto rounded-lg bg-gray-800">
				<table class="w-full text-sm">
					<thead>
						<tr class="border-b border-gray-700 text-left text-xs uppercase tracking-wider text-gray-500">
							<th class="px-4 py-3">Mount</th>
							<th class="px-4 py-3">Name</th>
							<th class="px-4 py-3">Type</th>
							<th class="px-4 py-3">Size</th>
							<th class="px-4 py-3">Used</th>
							<th class="px-4 py-3">Avail</th>
							<th class="px-4 py-3 w-48">Usage</th>
						</tr>
					</thead>
					<tbody>
						{#each disks as disk, i}
							<tr class="border-b border-gray-700/50 hover:bg-gray-700/30 {i % 2 === 1 ? 'bg-gray-800/50' : ''}">
								<td class="px-4 py-2 font-mono text-xs">{disk.mount_point}</td>
								<td class="px-4 py-2 text-gray-400">{disk.name}</td>
								<td class="px-4 py-2 text-gray-500">{disk.fs_type}</td>
								<td class="px-4 py-2">{formatBytes(disk.total_bytes)}</td>
								<td class="px-4 py-2">{formatBytes(disk.used_bytes)}</td>
								<td class="px-4 py-2">{formatBytes(disk.available_bytes)}</td>
								<td class="px-4 py-2">
									<div class="flex items-center gap-2">
										<div class="h-2 flex-1 rounded-full bg-gray-700">
											<div
												class="h-2 rounded-full {diskColor(disk.use_percent)}"
												style="width: {Math.min(disk.use_percent, 100)}%"
											></div>
										</div>
										<span class="w-10 text-right text-xs text-gray-400">{disk.use_percent.toFixed(0)}%</span>
									</div>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		</div>
	{/if}
</div>
