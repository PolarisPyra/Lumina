=== FUN_14003ac50 14003ac50

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14003ac50(longlong param_1)

{
  int *piVar1;
  short sVar2;
  longlong *plVar3;
  undefined8 *puVar4;
  longlong lVar5;
  int iVar6;
  undefined8 uVar7;
  double dVar8;
  undefined1 auStack_48 [32];
  longlong local_28;
  longlong local_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  iVar6 = 0;
  local_20 = 0;
  plVar3 = (longlong *)FUN_140101490();
  if (plVar3 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_20 = (**(code **)(*plVar3 + 0x18))(plVar3);
  local_20 = local_20 + 0x18;
  FUN_1400f634c(param_1 + 0x1b0,&local_20);
  if (0 < *(int *)(local_20 + -0x10)) {
    lVar5 = 0;
    do {
      if ((lVar5 < 0) || (*(int *)(local_20 + -0x10) < iVar6)) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80070057);
      }
      sVar2 = *(short *)(local_20 + lVar5 * 2);
      if ((9 < (ushort)(sVar2 - 0x30U)) && (sVar2 != 0x2e)) {
        puVar4 = (undefined8 *)FUN_1400c0ae0(local_20,&local_28,0x1a8);
        FUN_140100198(*puVar4,0x30,0);
        LOCK();
        piVar1 = (int *)(local_28 + -8);
        iVar6 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar6 < 2) {
          (**(code **)(**(longlong **)(local_28 + -0x18) + 8))();
        }
        goto LAB_14003ad24;
      }
      iVar6 = iVar6 + 1;
      lVar5 = lVar5 + 1;
    } while (lVar5 < *(int *)(local_20 + -0x10));
  }
  uVar7 = FUN_1402ad1bc();
  uVar7 = FUN_1402ad80c(uVar7,DAT_140398778);
  dVar8 = (double)FUN_1402ad848(uVar7,0);
  *(float *)(param_1 + 0x1a8) = (float)dVar8;
  FUN_1400ffd50(param_1);
LAB_14003ad24:
  LOCK();
  piVar1 = (int *)(local_20 + -8);
  iVar6 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar6 < 2) {
    (**(code **)(**(longlong **)(local_20 + -0x18) + 8))();
  }
  return;
}


=== FUN_14003d0c0 14003d0c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14003d0c0(longlong param_1)

{
  int *piVar1;
  short sVar2;
  longlong *plVar3;
  undefined8 *puVar4;
  longlong lVar5;
  int iVar6;
  undefined8 uVar7;
  double dVar8;
  undefined1 auStack_48 [32];
  longlong local_28;
  longlong local_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  iVar6 = 0;
  local_20 = 0;
  plVar3 = (longlong *)FUN_140101490();
  if (plVar3 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_20 = (**(code **)(*plVar3 + 0x18))(plVar3);
  local_20 = local_20 + 0x18;
  FUN_1400f634c(param_1 + 0x1b0,&local_20);
  if (0 < *(int *)(local_20 + -0x10)) {
    lVar5 = 0;
    do {
      if ((lVar5 < 0) || (*(int *)(local_20 + -0x10) < iVar6)) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80070057);
      }
      sVar2 = *(short *)(local_20 + lVar5 * 2);
      if ((9 < (ushort)(sVar2 - 0x30U)) && (1 < (ushort)(sVar2 - 0x2dU))) {
        puVar4 = (undefined8 *)FUN_1400c0ae0(local_20,&local_28,0x1a8);
        FUN_140100198(*puVar4,0x30,0);
        LOCK();
        piVar1 = (int *)(local_28 + -8);
        iVar6 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar6 < 2) {
          (**(code **)(**(longlong **)(local_28 + -0x18) + 8))();
        }
        goto LAB_14003d19e;
      }
      iVar6 = iVar6 + 1;
      lVar5 = lVar5 + 1;
    } while (lVar5 < *(int *)(local_20 + -0x10));
  }
  uVar7 = FUN_1402ad1bc();
  uVar7 = FUN_1402ad80c(uVar7,DAT_140398778);
  dVar8 = (double)FUN_1402ad848(uVar7,DAT_140398848);
  *(float *)(param_1 + 0x1a8) = (float)dVar8;
  FUN_1400ffd50(param_1);
LAB_14003d19e:
  LOCK();
  piVar1 = (int *)(local_20 + -8);
  iVar6 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar6 < 2) {
    (**(code **)(**(longlong **)(local_20 + -0x18) + 8))();
  }
  return;
}


=== FUN_14003a110 14003a110

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14003a110(longlong param_1)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  longlong *plVar4;
  undefined8 *puVar5;
  undefined1 auStack_48 [32];
  longlong local_28;
  longlong local_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  local_20 = 0;
  plVar4 = (longlong *)FUN_140101490();
  if (plVar4 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_20 = (**(code **)(*plVar4 + 0x18))(plVar4);
  local_20 = local_20 + 0x18;
  FUN_1400f634c(param_1 + 0x1b0,&local_20);
  iVar2 = FUN_1402a8c84(local_20);
  FUN_1400f634c(param_1 + 0x2a0,&local_20);
  iVar3 = FUN_1402a8c84(local_20);
  if ((iVar2 < 1) || (iVar3 < 1)) {
    puVar5 = (undefined8 *)FUN_1400c0c00(&DAT_140406500,&local_28,0x1a9,&DAT_140347924);
    FUN_140100198(*puVar5,0x30,0);
    LOCK();
    piVar1 = (int *)(local_28 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_28 + -0x18) + 8))();
    }
  }
  else {
    *(int *)(param_1 + 0x1a8) = iVar2;
    *(int *)(param_1 + 0x1ac) = iVar3;
    FUN_1400ffd50(param_1);
  }
  LOCK();
  piVar1 = (int *)(local_20 + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_20 + -0x18) + 8))();
  }
  return;
}


