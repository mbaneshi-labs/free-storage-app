<script lang="ts">
	import {
		fetchSystem,
		fetchProcesses,
		type SystemSnapshot,
		type ProcessInfo
	} from '$lib/api/client';

	let system: SystemSnapshot | null = $state(null);
	let processes: ProcessInfo[] = $state([]);
	let error: string | null = $state(null);
	let refreshing = $state(false);
	let lastUpdate: Date | null = $state(null);

	function formatBytes(bytes: number): string {
		if (bytes === 0) return '0 B';
		const units = ['B', 'KB', 'MB', 'GB', 'TB'];
		const i = Math.floor(Math.log(bytes) / Math.log(1024));
		return `${(bytes / Math.pow(1024, i)).toFixed(1)} ${units[i]}`;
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

	async function refresh() {
		refreshing = true;
		try {
			const [sys, procs] = await Promise.all([fetchSystem(), fetchProcesses('cpu')]);
			system = sys;
			processes = procs;
			error = null;
			lastUpdate = new Date();
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to load data';
		} finally {
			refreshing = false;
		}
	}

	// Auto-refresh every 2 seconds
	$effect(() => {
		refresh();
		const interval = setInterval(refresh, 2000);
		return () => clearInterval(interval);
	});
</script>

<div class="space-y-6">
	<div class="flex items-center justify-between">
		<h1 class="text-2xl font-semibold">System Monitor</h1>
		<div class="flex items-center gap-3">
			{#if lastUpdate}
				<span class="text-xs text-gray-500">
					Updated {lastUpdate.toLocaleTimeString()}
				</span>
			{/if}
			<button
				onclick={refresh}
				disabled={refreshing}
				class="flex items-center gap-2 rounded-lg border border-gray-700 bg-gray-800 px-3 py-1.5 text-sm text-gray-300 transition-colors hover:bg-gray-700 disabled:opacity-50"
			>
				<svg class="h-4 w-4 {refreshing ? 'animate-spin' : ''}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
					<path d="M21 12a9 9 0 11-6.219-8.56" stroke-linecap="round"/>
				</svg>
				Refresh
			</button>
		</div>
	</div>

	{#if error}
		<div class="rounded-lg border border-red-800 bg-red-950 p-4 text-red-300">
			<p class="font-medium">Connection Error</p>
			<p class="mt-1 text-sm">{error}</p>
		</div>
	{/if}

	{#if system}
		<!-- CPU & Memory gauges -->
		<div class="grid gap-4 sm:grid-cols-2">
			<!-- CPU gauge -->
			<div class="rounded-lg bg-gray-800 p-6">
				<div class="mb-2 flex items-center justify-between">
					<span class="text-sm font-medium uppercase tracking-wider text-gray-400">CPU Usage</span>
					<span class="text-2xl font-bold">{system.cpu.total_usage.toFixed(1)}%</span>
				</div>
				<div class="text-xs text-gray-500 mb-3">{system.cpu.brand} &middot; {system.cpu.core_count} cores</div>
				<div class="h-4 w-full rounded-full bg-gray-700">
					<div
						class="h-4 rounded-full transition-all {cpuColor(system.cpu.total_usage)}"
						style="width: {Math.min(system.cpu.total_usage, 100)}%"
					></div>
				</div>
				<!-- Per-core bars -->
				{#if system.cpu.cores.length > 0}
					<div class="mt-3 grid grid-cols-4 gap-1">
						{#each system.cpu.cores as core, i}
							<div class="flex items-center gap-1">
								<span class="w-4 text-right text-[10px] text-gray-600">{i}</span>
								<div class="h-1.5 flex-1 rounded-full bg-gray-700">
									<div
										class="h-1.5 rounded-full {cpuColor(core.usage)}"
										style="width: {Math.min(core.usage, 100)}%"
									></div>
								</div>
							</div>
						{/each}
					</div>
				{/if}
			</div>

			<!-- Memory gauge -->
			<div class="rounded-lg bg-gray-800 p-6">
				<div class="mb-2 flex items-center justify-between">
					<span class="text-sm font-medium uppercase tracking-wider text-gray-400">Memory</span>
					<span class="text-2xl font-bold">{system.memory.usage_percent.toFixed(1)}%</span>
				</div>
				<div class="text-xs text-gray-500 mb-3">
					{formatBytes(system.memory.used)} / {formatBytes(system.memory.total)}
				</div>
				<div class="h-4 w-full rounded-full bg-gray-700">
					<div
						class="h-4 rounded-full transition-all {memColor(system.memory.usage_percent)}"
						style="width: {Math.min(system.memory.usage_percent, 100)}%"
					></div>
				</div>
				{#if system.memory.swap_total > 0}
					<div class="mt-3">
						<div class="flex items-center justify-between text-xs text-gray-500">
							<span>Swap</span>
							<span>{formatBytes(system.memory.swap_used)} / {formatBytes(system.memory.swap_total)}</span>
						</div>
						<div class="mt-1 h-2 w-full rounded-full bg-gray-700">
							<div
								class="h-2 rounded-full bg-purple-500"
								style="width: {system.memory.swap_total > 0 ? Math.min((system.memory.swap_used / system.memory.swap_total) * 100, 100) : 0}%"
							></div>
						</div>
					</div>
				{/if}

				<!-- Load average -->
				<div class="mt-4 flex gap-4 text-xs text-gray-500">
					<span>Load: {system.load_average.one.toFixed(2)}</span>
					<span>{system.load_average.five.toFixed(2)}</span>
					<span>{system.load_average.fifteen.toFixed(2)}</span>
				</div>
			</div>
		</div>

		<!-- Process table -->
		<div>
			<div class="mb-3 flex items-center justify-between">
				<h2 class="text-lg font-medium">Processes</h2>
				<span class="text-xs text-gray-500">{processes.length} total, showing top 50</span>
			</div>
			<div class="overflow-x-auto rounded-lg bg-gray-800">
				<table class="w-full text-sm">
					<thead>
						<tr class="border-b border-gray-700 text-left text-xs uppercase tracking-wider text-gray-500">
							<th class="px-4 py-3 w-20">PID</th>
							<th class="px-4 py-3">Name</th>
							<th class="px-4 py-3 w-24 text-right">CPU%</th>
							<th class="px-4 py-3 w-24 text-right">Memory</th>
							<th class="px-4 py-3">Command</th>
						</tr>
					</thead>
					<tbody>
						{#each processes.slice(0, 50) as proc, i}
							<tr class="border-b border-gray-700/50 hover:bg-gray-700/30 {i % 2 === 1 ? 'bg-gray-750/30' : ''}" style="{i % 2 === 1 ? 'background-color: rgba(55, 65, 81, 0.2);' : ''}">
								<td class="px-4 py-1.5 font-mono text-xs text-gray-400">{proc.pid}</td>
								<td class="px-4 py-1.5 font-medium">{proc.name}</td>
								<td class="px-4 py-1.5 text-right font-mono text-xs">
									<span class={proc.cpu_percent > 50 ? 'text-red-400' : proc.cpu_percent > 10 ? 'text-yellow-400' : 'text-gray-300'}>
										{proc.cpu_percent.toFixed(1)}
									</span>
								</td>
								<td class="px-4 py-1.5 text-right font-mono text-xs text-gray-300">
									{formatBytes(proc.memory_bytes)}
								</td>
								<td class="px-4 py-1.5 max-w-xs truncate font-mono text-xs text-gray-500">
									{proc.command}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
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
</div>
