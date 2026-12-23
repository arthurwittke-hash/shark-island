const MINUTO_MS = 60_000;
const MINUTOS_POR_HORA = 60;
const AGORA_MS = 10_000;

export function haQuantoTempo(quando: number, agora: number): string {
  const passou = agora - quando;
  if (passou < AGORA_MS) return 'agora';
  if (passou < MINUTO_MS) return `há ${Math.floor(passou / 1000)} s`;
  const minutos = Math.floor(passou / MINUTO_MS);
  if (minutos < MINUTOS_POR_HORA) return `há ${minutos} min`;
  return `há ${Math.floor(minutos / MINUTOS_POR_HORA)} h`;
}
