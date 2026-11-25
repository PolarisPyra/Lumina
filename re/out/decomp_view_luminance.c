=== FUN_1400024c0 1400024c0

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400024c0(uint param_1)

{
  float fVar1;
  float fVar2;
  
  fVar1 = DAT_1403985e0;
  if (DAT_1403985e0 < (float)(param_1 & 0xff) / DAT_1403987e0) {
    FUN_1402d0a00(param_1,DAT_1403986c0);
  }
  if (fVar1 < (float)(param_1 >> 8 & 0xff) / DAT_1403987e0) {
    FUN_1402d0a00();
  }
  fVar2 = (float)(param_1 >> 0x10 & 0xff) / DAT_1403987e0;
  if (fVar1 < fVar2) {
    FUN_1402d0a00((fVar2 + _DAT_1403985e8) / _DAT_140398624,DAT_1403986c0);
  }
  return;
}


