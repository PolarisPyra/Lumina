=== FUN_1400de6f0 1400de6f0

void FUN_1400de6f0(longlong param_1)

{
  longlong *plVar1;
  longlong lVar2;
  
  FUN_1400d0090(*(undefined8 *)(param_1 + 0xe8));
  FUN_1400f576c(param_1);
  plVar1 = (longlong *)FUN_14010423c();
  lVar2 = 0;
  if (plVar1 != (longlong *)0x0) {
    lVar2 = (**(code **)(*plVar1 + 0xe8))(plVar1);
  }
                    /* WARNING: Could not recover jumptable at 0x0001400de735. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*(longlong *)(lVar2 + 0x7d20) + 0x748))();
  return;
}


