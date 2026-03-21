export class ApiError extends Error {
	constructor(
		public status: number,
		public statusText: string,
		message: string
	) {
		super(message);
		this.name = 'ApiError';
	}
}

export async function fetchApi<T>(path: string): Promise<T> {
	let response: Response;
	try {
		response = await fetch(path);
	} catch {
		throw new ApiError(
			0,
			'NetworkError',
			"Cannot connect to fs server. Run 'fs serve' first."
		);
	}

	if (!response.ok) {
		const body = await response.text().catch(() => '');
		throw new ApiError(
			response.status,
			response.statusText,
			body || `Request failed: ${response.status} ${response.statusText}`
		);
	}

	return response.json() as Promise<T>;
}

// ---------------------------------------------------------------------------
// System types (matches SystemSnapshot from fs_system)
// ---------------------------------------------------------------------------

export interface CpuCoreInfo {
	name: string;
	usage: number;
}

export interface CpuInfo {
	brand: string;
	core_count: number;
	total_usage: number;
	cores: CpuCoreInfo[];
}

export interface MemoryInfo {
	total: number;
	used: number;
	available: number;
	usage_percent: number;
	swap_total: number;
	swap_used: number;
}

export interface NetworkInterfaceInfo {
	name: string;
	bytes_received: number;
	bytes_transmitted: number;
}

export interface NetworkInfo {
	interfaces: NetworkInterfaceInfo[];
	total_received: number;
	total_transmitted: number;
}

export interface LoadAverage {
	one: number;
	five: number;
	fifteen: number;
}

export interface ProcessEntry {
	pid: number;
	name: string;
	cpu_usage: number;
	memory: number;
}

export interface SystemSnapshot {
	hostname: string;
	os: string;
	kernel: string;
	uptime: number;
	cpu: CpuInfo;
	memory: MemoryInfo;
	network: NetworkInfo;
	load_average: LoadAverage;
	top_processes: ProcessEntry[];
}

// ---------------------------------------------------------------------------
// Disk types (matches MountInfo from fs_disks)
// ---------------------------------------------------------------------------

export interface MountInfo {
	name: string;
	mount_point: string;
	fs_type: string;
	total_bytes: number;
	used_bytes: number;
	available_bytes: number;
	use_percent: number;
	is_removable: boolean;
}

// ---------------------------------------------------------------------------
// Process types (matches ProcessInfo from fs_procs)
// ---------------------------------------------------------------------------

export interface ProcessInfo {
	pid: number;
	ppid: number;
	name: string;
	command: string;
	cpu_percent: number;
	memory_bytes: number;
	status: string;
	user: string;
	start_time: number;
}

// ---------------------------------------------------------------------------
// Usage types (matches DiskTree from fs_usage)
// ---------------------------------------------------------------------------

export interface DiskTree {
	name: string;
	path: string;
	size: number;
	children: DiskTree[];
}

// ---------------------------------------------------------------------------
// Find types (matches FindResult from fs_finder)
// ---------------------------------------------------------------------------

export interface FindResult {
	path: string;
	depth: number;
	is_dir: boolean;
	is_symlink: boolean;
	size?: number;
}

// ---------------------------------------------------------------------------
// Grep types (matches GrepMatch from fs_grep)
// ---------------------------------------------------------------------------

export interface MatchRange {
	start: number;
	end: number;
}

export interface GrepMatch {
	path: string;
	line_number: number;
	line_content: string;
	match_ranges: MatchRange[];
}

// ---------------------------------------------------------------------------
// Typed fetch helpers
// ---------------------------------------------------------------------------

export function fetchSystem(): Promise<SystemSnapshot> {
	return fetchApi<SystemSnapshot>('/api/system');
}

export function fetchDisks(): Promise<MountInfo[]> {
	return fetchApi<MountInfo[]>('/api/disks');
}

export function fetchProcesses(sort: string = 'cpu'): Promise<ProcessInfo[]> {
	return fetchApi<ProcessInfo[]>(`/api/ps?sort=${encodeURIComponent(sort)}`);
}

export function fetchUsage(path: string = '.', depth: number = 3): Promise<DiskTree> {
	return fetchApi<DiskTree>(`/api/usage?path=${encodeURIComponent(path)}&depth=${depth}`);
}

export function fetchFind(
	path: string = '.',
	pattern?: string,
	fileType?: string,
	extension?: string,
	maxDepth?: number
): Promise<FindResult[]> {
	const params = new URLSearchParams({ path });
	if (pattern) params.set('pattern', pattern);
	if (fileType) params.set('type', fileType);
	if (extension) params.set('extension', extension);
	if (maxDepth !== undefined) params.set('max_depth', String(maxDepth));
	return fetchApi<FindResult[]>(`/api/find?${params}`);
}

export function fetchGrep(pattern: string, path: string = '.'): Promise<GrepMatch[]> {
	return fetchApi<GrepMatch[]>(
		`/api/grep?pattern=${encodeURIComponent(pattern)}&path=${encodeURIComponent(path)}`
	);
}

// Keep old aliases for backward compatibility
export type SystemInfo = SystemSnapshot;
export type DisksResponse = { disks: MountInfo[] };
export type DiskInfo = MountInfo;

