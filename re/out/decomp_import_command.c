=== FUN_1400ea7d0 1400ea7d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ea7d0(void)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  undefined8 uVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong lVar7;
  undefined4 extraout_XMM0_Da;
  undefined4 extraout_XMM0_Da_00;
  undefined4 uVar8;
  undefined1 auStack_638 [32];
  undefined4 local_618;
  longlong local_610;
  undefined8 local_608;
  undefined4 local_600;
  undefined4 local_5f8;
  undefined4 local_5e8;
  longlong local_5e0 [7];
  undefined1 local_5a8 [1424];
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_638;
  local_5e8 = 0;
  FUN_1402d2e00(local_5a8,0,0x590);
  plVar3 = (longlong *)FUN_14010423c();
  if (plVar3 == (longlong *)0x0) {
    uVar4 = 0;
    uVar8 = extraout_XMM0_Da;
  }
  else {
    uVar4 = (**(code **)(*plVar3 + 0xe8))(plVar3);
    uVar8 = extraout_XMM0_Da_00;
  }
  plVar3 = (longlong *)FUN_1400c0ae0(uVar8,local_5e0,0x15c);
  local_5e0[5] = 0;
  if (*(longlong **)(*plVar3 + -0x18) != (longlong *)0x0) {
    plVar5 = (longlong *)(**(code **)(**(longlong **)(*plVar3 + -0x18) + 0x20))();
    if (plVar5 != (longlong *)0x0) goto LAB_1400ea87e;
  }
  plVar5 = (longlong *)FUN_140101490();
  plVar5 = (longlong *)(**(code **)(*plVar5 + 0x20))(plVar5);
LAB_1400ea87e:
  if (plVar5 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_5e0[5] = (**(code **)(*plVar5 + 0x18))();
  local_5e0[5] = local_5e0[5] + 0x18;
  local_5e8 = 1;
  local_618 = 0x5f;
  FUN_140008be0(local_5e0 + 5,*plVar3,*(undefined4 *)(*plVar3 + -0x10),
                L" (*.ugc;*.sus)|*.ugc;*.sus|UMIGURI Chart (*.ugc)|*.ugc|Sliding Universal Score (*.sus)|*.sus|||"
               );
  lVar7 = local_5e0[5];
  local_5f8 = 1;
  local_600 = 0;
  local_610 = local_5e0[5];
  local_618 = 0x2201004;
  local_608 = uVar4;
  uVar8 = FUN_1401298e8(local_5a8,1,&DAT_14034796c,&DAT_14034796c);
  LOCK();
  piVar1 = (int *)(lVar7 + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    uVar8 = (**(code **)(**(longlong **)(lVar7 + -0x18) + 8))();
  }
  LOCK();
  piVar1 = (int *)(local_5e0[0] + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    uVar8 = (**(code **)(**(longlong **)(local_5e0[0] + -0x18) + 8))();
  }
  local_5e0[6] = 0;
  FUN_1400c0ae0(uVar8,local_5e0 + 6,0x15b);
  lVar7 = local_5e0[6];
  lVar6 = FUN_1401210a8(local_5a8);
  *(longlong *)(lVar6 + 0x58) = lVar7;
  lVar7 = FUN_14012a628(local_5a8);
  if (lVar7 == 1) {
    local_5e0[5] = 0;
    FUN_14012a808(local_5a8,local_5e0 + 5);
    lVar7 = -1;
    do {
      lVar7 = lVar7 + 1;
    } while (*(short *)(local_5e0[5] + lVar7 * 2) != 0);
    local_5e0[1] = 0;
    local_5e0[2] = 0;
    local_5e0[3] = 0;
    local_5e0[4] = 0;
    uVar8 = FUN_140003b50(local_5e0 + 1);
    FUN_1400bfba0(uVar8,local_5e0 + 1);
    LOCK();
    piVar1 = (int *)(local_5e0[5] + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 < 2) {
      (**(code **)(**(longlong **)(local_5e0[5] + -0x18) + 8))();
    }
  }
  LOCK();
  piVar1 = (int *)(local_5e0[6] + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_5e0[6] + -0x18) + 8))();
  }
  FUN_140129d00(local_5a8);
  return;
}


