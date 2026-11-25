=== FUN_1400e9370 1400e9370

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_1400e9370(longlong param_1)

{
  int *piVar1;
  int iVar2;
  code *pcVar3;
  int iVar4;
  undefined8 *puVar5;
  longlong local_res8;
  undefined8 local_28;
  int local_20;
  int local_1c;
  
  DAT_140404284 = 1;
  pcVar3 = *(code **)(*(longlong *)(param_1 + 0x6d90) + 0x648);
  local_1c = (int)(*(float *)(param_1 + 0x9ec8) * _DAT_1403987dc);
  local_20 = (int)(*(float *)(param_1 + 0x9ec8) * _DAT_1403987fc);
  local_28 = 0;
  puVar5 = (undefined8 *)FUN_1400c0ae0(local_1c,&local_res8,0x82);
  iVar4 = (*pcVar3)(param_1 + 0x6d90,*puVar5,param_1,&local_28,1,0x82,0x46008240,0x20,0xf,0);
  LOCK();
  piVar1 = (int *)(local_res8 + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_res8 + -0x18) + 8))();
  }
  if (iVar4 != 0) {
    (**(code **)(*(longlong *)(param_1 + 0x6d90) + 0x3d8))(param_1 + 0x6d90,0xf000);
    pcVar3 = *(code **)(*(longlong *)(param_1 + 0x7450) + 0x648);
    local_1c = (int)(*(float *)(param_1 + 0x9ec8) * _DAT_1403987dc);
    local_20 = (int)(*(float *)(param_1 + 0x9ec8) * _DAT_1403987f8);
    local_28 = 0;
    puVar5 = (undefined8 *)FUN_1400c0ae0(local_1c,&local_res8,0x83);
    iVar4 = (*pcVar3)(param_1 + 0x7450,*puVar5,param_1,&local_28,1,0x83,0x46008240,0x20,0xf,0);
    LOCK();
    piVar1 = (int *)(local_res8 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_res8 + -0x18) + 8))();
    }
    if (iVar4 != 0) {
      (**(code **)(*(longlong *)(param_1 + 0x7450) + 0x3d8))(param_1 + 0x7450,0xf000);
      pcVar3 = *(code **)(*(longlong *)(param_1 + 0x7d20) + 0x648);
      local_1c = (int)(*(float *)(param_1 + 0x9ec8) * _DAT_1403987f8);
      local_20 = (int)(*(float *)(param_1 + 0x9ec8) * _DAT_1403987dc);
      local_28 = 0;
      puVar5 = (undefined8 *)FUN_1400c0ae0(local_1c,&local_res8,0x20f);
      iVar4 = (*pcVar3)(param_1 + 0x7d20,*puVar5,param_1,&local_28,1,0x20f,0x46004000,0x20,0xf,0);
      LOCK();
      piVar1 = (int *)(local_res8 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_res8 + -0x18) + 8))();
      }
      if (iVar4 != 0) {
        (**(code **)(*(longlong *)(param_1 + 0x7d20) + 0x3d8))(param_1 + 0x7d20,0xf000);
        *(undefined **)(param_1 + 0x8b18) = &DAT_1404067a8;
        pcVar3 = *(code **)(*(longlong *)(param_1 + 0x8550) + 0x648);
        local_1c = (int)(*(float *)(param_1 + 0x9ec8) * _DAT_1403987ec);
        local_20 = (int)(*(float *)(param_1 + 0x9ec8) * _DAT_1403987d4);
        local_28 = 0;
        puVar5 = (undefined8 *)FUN_1400c0ae0(local_1c,&local_res8,0x225);
        iVar4 = (*pcVar3)(param_1 + 0x8550,*puVar5,param_1,&local_28,1,0x225,0x46004001,0x20,0xf,0);
        LOCK();
        piVar1 = (int *)(local_res8 + -8);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 < 2) {
          (**(code **)(**(longlong **)(local_res8 + -0x18) + 8))();
        }
        if (iVar4 != 0) {
          (**(code **)(*(longlong *)(param_1 + 0x8550) + 0x3d8))(param_1 + 0x8550,0xf000);
          return 1;
        }
      }
    }
  }
  return 0;
}


