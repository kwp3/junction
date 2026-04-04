import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { AddShortcutForm } from '../src/components/AddShortcutForm';

function renderForm(overrides: Record<string, unknown> = {}) {
  return render(
    <AddShortcutForm
      onSubmit={vi.fn()}
      onCancel={vi.fn()}
      {...overrides}
    />
  );
}

describe('AddShortcutForm', () => {
  it('renders name, path, and action inputs', () => {
    renderForm();
    expect(screen.getByPlaceholderText(/name/i)).toBeInTheDocument();
    expect(screen.getByPlaceholderText(/path/i)).toBeInTheDocument();
    expect(screen.getByRole('combobox')).toBeInTheDocument();
  });

  it('auto-detects Windows OS tag from C:\\\\ path', () => {
    renderForm();
    fireEvent.change(screen.getByPlaceholderText(/path/i), {
      target: { value: 'C:\\\\Users\\\\ken' },
    });
    expect(screen.getByText((content, element) => {
      return element?.tagName.toLowerCase() === 'strong' && content === 'windows';
    })).toBeInTheDocument();
  });

  it('auto-detects WSL2 OS tag from tilde path', () => {
    renderForm();
    fireEvent.change(screen.getByPlaceholderText(/path/i), {
      target: { value: '~/projects' },
    });
    expect(screen.getByText((content, element) => {
      return element?.tagName.toLowerCase() === 'strong' && content === 'wsl2';
    })).toBeInTheDocument();
  });

  it('calls onSubmit with correct data on valid form submit', () => {
    const onSubmit = vi.fn();
    renderForm({ onSubmit });
    fireEvent.change(screen.getByPlaceholderText(/name/i), {
      target: { value: 'My Folder' },
    });
    fireEvent.change(screen.getByPlaceholderText(/path/i), {
      target: { value: '~/projects' },
    });
    fireEvent.click(screen.getByText('Save'));
    expect(onSubmit).toHaveBeenCalledWith(expect.objectContaining({
      name: 'My Folder',
      path: '~/projects',
      osTag: 'wsl2',
    }));
  });

  it('calls onCancel when Cancel is clicked', () => {
    const onCancel = vi.fn();
    renderForm({ onCancel });
    fireEvent.click(screen.getByText('Cancel'));
    expect(onCancel).toHaveBeenCalled();
  });

  it('pre-fills fields when initial shortcut is provided', () => {
    renderForm({
      initial: {
        id: '1',
        name: 'Dev',
        path: '~/dev',
        action: 'vscode',
        osTag: 'wsl2',
      },
    });
    expect(screen.getByPlaceholderText(/name/i)).toHaveValue('Dev');
    expect(screen.getByPlaceholderText(/path/i)).toHaveValue('~/dev');
  });
});
