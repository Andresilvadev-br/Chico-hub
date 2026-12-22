import { cutout } from "./cutout.ts";

onmessage = async (e: MessageEvent<{ id: number; blob: Blob; holes: boolean }>) => {
  const { id, blob, holes } = e.data;
  try {
    postMessage({ id, blob: await cutout(await createImageBitmap(blob), holes) });
  } catch (err) {
    postMessage({ id, error: String(err) });
  }
};
