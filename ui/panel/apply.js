// Write one setting, then read the mouse again: the panel only shows what the mouse reports.
export async function applySetting(client, row, value) {
  let error;
  try {
    await row.write(client, value);
  } catch (e) {
    error = e?.message ?? String(e);
  }
  try {
    const status = await client.readStatus();
    return { ok: !error && row.read(status) === value, status, error };
  } catch (e) {
    return { ok: false, status: null, error: error ?? e?.message ?? String(e) };
  }
}
