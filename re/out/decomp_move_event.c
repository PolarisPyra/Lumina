=== FUN_1400aad60 1400aad60

ulonglong FUN_1400aad60(undefined8 param_1,undefined8 param_2,longlong param_3)

{
  uint uVar1;
  uint3 uVar2;
  ulonglong in_RAX;
  
  if (DAT_1404066cc != 0x8016) {
    return in_RAX & 0xffffffffffffff00;
  }
  uVar1 = *(int *)(param_3 + 0x48) - 10;
  uVar2 = (uint3)(uVar1 >> 8);
  if ((uVar1 & 0xfffffffd) == 0) {
    return CONCAT71((uint7)uVar2,1);
  }
  return (ulonglong)CONCAT31(uVar2,*(int *)(param_3 + 0x48) == 0xb);
}


