<script lang="ts">
	import { convertFileSrc } from '@tauri-apps/api/core';
	import type { Observation } from '$lib/types/index.js';

	interface Props {
		observations: Observation[];
		onUpdateNotes?: (id: number, notes: string) => void;
	}

	let { observations, onUpdateNotes }: Props = $props();

	// Track which observation has its notes field open for editing.
	let editingId = $state<number | null>(null);
	let editingNotes = $state('');

	function startEdit(obs: Observation) {
		editingId = obs.id;
		editingNotes = obs.notes ?? '';
	}

	function cancelEdit() {
		editingId = null;
		editingNotes = '';
	}

	function saveEdit(obs: Observation) {
		if (onUpdateNotes) {
			onUpdateNotes(obs.id, editingNotes);
			// Optimistically update the local record.
			obs.notes = editingNotes;
		}
		editingId = null;
		editingNotes = '';
	}

	function formatDate(timestamp: string): string {
		try {
			return new Date(timestamp).toLocaleDateString(undefined, {
				year: 'numeric',
				month: 'short',
				day: 'numeric'
			});
		} catch {
			return timestamp;
		}
	}

	function formatCoords(lat?: number, lon?: number): string {
		if (lat == null || lon == null) return '';
		return `${lat.toFixed(4)}, ${lon.toFixed(4)}`;
	}
</script>

<div class="observation-list">
	{#if observations.length === 0}
		<p class="empty">No observations recorded yet.</p>
	{:else}
		{#each observations as obs (obs.id)}
			<div class="obs-card">
				<div class="obs-top">
					<div class="obs-photo-wrap">
						<img
							src={convertFileSrc(obs.photo_path)}
							alt="Photo taken {formatDate(obs.timestamp)}"
							class="obs-photo"
							loading="lazy"
						/>
					</div>
					<div class="obs-meta">
						<span class="obs-date">{formatDate(obs.timestamp)}</span>
						{#if obs.season}
							<span class="obs-season">{obs.season}</span>
						{/if}
						{#if obs.latitude != null && obs.longitude != null}
							<span class="obs-coords">{formatCoords(obs.latitude, obs.longitude)}</span>
						{/if}
					</div>
				</div>

				<div class="obs-notes">
					{#if editingId === obs.id}
						<textarea
							class="notes-input"
							bind:value={editingNotes}
							placeholder="Write your notes…"
							rows={3}
						></textarea>
						<div class="notes-actions">
							<button class="btn-save" onclick={() => saveEdit(obs)}>Save</button>
							<button class="btn-cancel" onclick={cancelEdit}>Cancel</button>
						</div>
					{:else}
						<button class="notes-display" onclick={() => startEdit(obs)}>
							{#if obs.notes}
								<span class="notes-text">{obs.notes}</span>
							{:else}
								<span class="notes-placeholder">Add notes…</span>
							{/if}
						</button>
					{/if}
				</div>
			</div>
		{/each}
	{/if}
</div>

<style>
	.observation-list {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.empty {
		color: #8a7a6a;
		font-style: italic;
		text-align: center;
		padding: 1rem 0;
	}

	.obs-card {
		background: #faf7f2;
		border: 1px solid #d4c5b3;
		border-radius: 6px;
		overflow: hidden;
	}

	.obs-top {
		display: flex;
		gap: 0.75rem;
		padding: 0.75rem;
	}

	.obs-photo-wrap {
		flex-shrink: 0;
		width: 64px;
		height: 64px;
		border-radius: 4px;
		overflow: hidden;
		background: #e8e3dc;
		border: 1px solid #d4c5b3;
	}

	.obs-photo {
		width: 100%;
		height: 100%;
		object-fit: cover;
		display: block;
	}

	.obs-meta {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		justify-content: center;
	}

	.obs-date {
		font-size: 0.9rem;
		color: #2a2520;
		font-weight: bold;
	}

	.obs-season {
		display: inline-block;
		font-size: 0.75rem;
		color: #5a7a5a;
		font-style: italic;
		text-transform: capitalize;
	}

	.obs-coords {
		font-size: 0.72rem;
		color: #8a7a6a;
		font-family: 'Courier New', monospace;
	}

	.obs-notes {
		border-top: 1px solid #e8e3dc;
		padding: 0.5rem 0.75rem;
	}

	.notes-display {
		display: block;
		width: 100%;
		text-align: left;
		background: none;
		border: none;
		padding: 0.25rem 0;
		cursor: pointer;
		font-family: Georgia, 'Times New Roman', serif;
	}

	.notes-text {
		font-size: 0.85rem;
		color: #3a3025;
		line-height: 1.4;
	}

	.notes-placeholder {
		font-size: 0.82rem;
		color: #b0a090;
		font-style: italic;
	}

	.notes-input {
		width: 100%;
		padding: 0.4rem 0.5rem;
		border: 1px solid #c4956a;
		border-radius: 4px;
		background: #fdf9f4;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 0.85rem;
		color: #2a2520;
		resize: vertical;
	}

	.notes-input:focus {
		outline: none;
		border-color: #a07840;
		box-shadow: 0 0 0 2px rgba(196, 149, 106, 0.2);
	}

	.notes-actions {
		display: flex;
		gap: 0.5rem;
		margin-top: 0.4rem;
	}

	.btn-save,
	.btn-cancel {
		padding: 0.3rem 0.8rem;
		border-radius: 3px;
		font-family: Georgia, 'Times New Roman', serif;
		font-size: 0.8rem;
		cursor: pointer;
		border: 1px solid;
	}

	.btn-save {
		background: #3a5a3a;
		border-color: #2a4a2a;
		color: #f4f1ec;
	}

	.btn-save:hover {
		background: #4a7a4a;
	}

	.btn-cancel {
		background: transparent;
		border-color: #c4956a;
		color: #5a4a3a;
	}

	.btn-cancel:hover {
		background: #f0ebe4;
	}
</style>
