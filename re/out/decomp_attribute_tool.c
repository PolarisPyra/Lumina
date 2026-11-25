=== FUN_1400e2a10 1400e2a10

undefined8 FUN_1400e2a10(longlong param_1,int param_2)

{
  HCURSOR hCursor;
  undefined8 uVar1;
  
  DAT_1404066cc = param_2;
  if ((*(char *)(*(longlong *)(param_1 + 0xf8) + 0x138) == '\0') &&
     (*(char *)(*(longlong *)(param_1 + 0xf8) + 0x30) == '\0')) {
    if (param_2 == 0x8017) {
      uVar1 = 0x215;
    }
    else if (param_2 == 0x8018) {
      uVar1 = 0x214;
    }
    else {
      uVar1 = 0x7f00;
      if (param_2 == 0x8045) {
        uVar1 = 0x216;
      }
    }
    hCursor = (HCURSOR)FUN_1400c0ea0(&DAT_140406500,uVar1);
    SetCursor(hCursor);
  }
  if (DAT_140406702 != '\0') {
    FUN_1400e39b0(param_1,0,0);
  }
  return 1;
}


=== 1400eaa40 <no function>
