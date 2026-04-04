import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { ShortcutCard } from '../src/components/ShortcutCard';
import { ToastProvider } from '../src/components/Toast';
import * as invoke from '../src/lib/invoke';

const mockShortcut = {
  id: '1',
  name: 'Downloads',
  path: 'C:\\Users\\ken\\Downloads',
  action: 'explorer' as const,
  osTag: 'windows' as const,
};

function renderCard(overrides: Record<string, unknown> = {}) {
  return render(
    <ToastProvider>
      <ShortcutCard
        shortcut={mockShortcut}
        editMode={false}
        onEdit={vi.fn()}
        onDelete={vi.fn()}
        {...overrides}
      />
    </ToastProvider>
  );
}

describe('ShortcutCard', () => {
  it('renders name and action label', () => {
    renderCard();
    expect(screen.getByText('Downloads')).toBeInTheDocument();
    expect(screen.getByText('Opens in Explorer')).toBeInTheDocument();
  });

  it('calls openInExplorer on click in normal mode', async () => {
    const spy = vi.spyOn(invoke, 'openInExplorer').mockResolvedValue(undefined);
    renderCard();
    fireEvent.click(screen.getByText('Downloads'));
    await waitFor(() => expect(spy).toHaveBeenCalledWith(mockShortcut.path));
  });

  it('does not show delete button in normal mode', () => {
    renderCard();
    expect(screen.queryByLabelText('Delete shortcut')).not.toBeInTheDocument();
  });

  it('shows delete button in edit mode', () => {
    renderCard({ editMode: true });
    expect(screen.getByLabelText('Delete shortcut')).toBeInTheDocument();
  });

  it('calls onEdit when clicked in edit mode', () => {
    const onEdit = vi.fn();
    renderCard({ editMode: true, onEdit });
    fireEvent.click(screen.getByText('Downloads'));
    expect(onEdit).toHaveBeenCalled();
  });

  it('calls onDelete when delete button clicked in edit mode', () => {
    const onDelete = vi.fn();
    renderCard({ editMode: true, onDelete });
    fireEvent.click(screen.getByLabelText('Delete shortcut'));
    expect(onDelete).toHaveBeenCalled();
  });
});
