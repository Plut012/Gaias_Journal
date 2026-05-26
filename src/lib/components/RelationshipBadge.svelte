<script lang="ts">
	interface Props {
		type: string;
		label?: string;
	}

	let { type, label }: Props = $props();

	const COLOR_MAP: Record<string, { bg: string; text: string }> = {
		pollination: { bg: '#f5e6cc', text: '#7a5010' },
		predation: { bg: '#f0d8d8', text: '#7a2020' },
		symbiosis: { bg: '#d8edd8', text: '#1a5a1a' },
		parasitism: { bg: '#ead8ea', text: '#5a1a5a' },
		habitat: { bg: '#e6dcc8', text: '#5a4010' },
		food_source: { bg: '#fae0c8', text: '#7a4010' }
	};

	const colors = $derived(COLOR_MAP[type] ?? { bg: '#e8e3dc', text: '#3a3025' });

	const displayLabel = $derived(label ?? type.replace('_', ' '));
</script>

<span
	class="badge"
	style:background={colors.bg}
	style:color={colors.text}
>
	{displayLabel}
</span>

<style>
	.badge {
		display: inline-block;
		padding: 2px 8px;
		border-radius: 10px;
		font-size: 0.72rem;
		font-family: Georgia, 'Times New Roman', serif;
		letter-spacing: 0.03em;
		white-space: nowrap;
		text-transform: capitalize;
	}
</style>
