<script lang="ts">
	interface Props {
		status: string;
		size?: 'small' | 'normal';
	}

	let { status, size = 'normal' }: Props = $props();

	const COLORS: Record<string, string> = {
		LC: '#2a6a2a',
		NT: '#4a6a2a',
		VU: '#6a5a1a',
		EN: '#8a4a1a',
		CR: '#8a2a1a',
		EW: '#5a1a5a',
		EX: '#5a1a5a'
	};

	const FULL_NAMES: Record<string, string> = {
		LC: 'Least Concern',
		NT: 'Near Threatened',
		VU: 'Vulnerable',
		EN: 'Endangered',
		CR: 'Critically Endangered',
		EW: 'Extinct in the Wild',
		EX: 'Extinct'
	};

	const color = $derived(COLORS[status] ?? '#5a4a3a');
	const fullName = $derived(FULL_NAMES[status] ?? status);
</script>

<span
	class="conservation-badge size-{size}"
	style:background-color={color}
	title={fullName}
>
	{status}
</span>

<style>
	.conservation-badge {
		display: inline-block;
		border-radius: 3px;
		color: #f4f1ec;
		font-weight: bold;
		letter-spacing: 0.04em;
		cursor: default;
		user-select: none;
	}

	.size-small {
		padding: 1px 6px;
		font-size: 0.72rem;
		border-radius: 10px;
	}

	.size-normal {
		padding: 3px 10px;
		font-size: 0.85rem;
		border-radius: 4px;
	}
</style>
