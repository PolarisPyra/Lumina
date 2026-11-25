=== FUN_1400e05c0 1400e05c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400e05c0(longlong param_1,int param_2)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong *plVar6;
  undefined8 uVar7;
  longlong lVar8;
  longlong *plVar9;
  wchar_t *pwVar10;
  longlong *plVar11;
  undefined1 auStack_7f8 [32];
  undefined4 local_7d8;
  longlong local_7c0;
  longlong *local_7b8;
  longlong local_7b0;
  longlong *plStack_7a8;
  undefined1 local_798 [1896];
  undefined1 local_30 [24];
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_7f8;
  if (param_2 == 0x805c) {
    lVar8 = *(longlong *)(param_1 + 0xe8);
    uVar3 = *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28);
    local_7b0 = 0;
    plStack_7a8 = (longlong *)0x0;
    FUN_1400e7550(&local_7b0);
    plVar11 = plStack_7a8;
    lVar4 = local_7b0;
    *(undefined4 *)(local_7b0 + 0x20) = uVar3;
    local_7c0 = local_7b0;
    local_7b8 = plStack_7a8;
    local_7b0 = 0;
    plStack_7a8 = (longlong *)0x0;
    plVar6 = *(longlong **)(lVar8 + 0x208);
    if (plVar6 == *(longlong **)(lVar8 + 0x210)) {
      FUN_1400d4540(lVar8 + 0x200,plVar6,&local_7c0);
      plVar6 = local_7b8;
    }
    else {
      *plVar6 = lVar4;
      plVar6[1] = (longlong)plVar11;
      *(longlong *)(lVar8 + 0x208) = *(longlong *)(lVar8 + 0x208) + 0x10;
      plVar6 = (longlong *)0x0;
    }
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      plVar11 = plVar6 + 1;
      lVar8 = *plVar11;
      *(int *)plVar11 = (int)*plVar11 + -1;
      UNLOCK();
      if ((int)lVar8 == 1) {
        (**(code **)*plVar6)(plVar6);
        LOCK();
        piVar1 = (int *)((longlong)plVar6 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    plVar6 = plStack_7a8;
    if (plStack_7a8 != (longlong *)0x0) {
      LOCK();
      plVar11 = plStack_7a8 + 1;
      lVar8 = *plVar11;
      *(int *)plVar11 = (int)*plVar11 + -1;
      UNLOCK();
      if ((int)lVar8 == 1) {
        (**(code **)*plStack_7a8)(plStack_7a8);
        LOCK();
        piVar1 = (int *)((longlong)plVar6 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    FUN_1401643b8(*(undefined8 *)(param_1 + 0xe8),0,0x7002,0);
  }
  else {
    pwVar10 = L"zigzag";
    if (param_2 != 0x80b0) {
      pwVar10 = (wchar_t *)0x0;
    }
    FUN_1402d2e00(local_798,0,0x780);
    plVar6 = (longlong *)FUN_14010423c();
    if (plVar6 == (longlong *)0x0) {
      uVar7 = 0;
    }
    else {
      uVar7 = (**(code **)(*plVar6 + 0xe8))(plVar6);
    }
    FUN_14003d380(local_798,uVar7,pwVar10);
    lVar8 = FUN_1400ff748(local_798);
    if (lVar8 == 1) {
      lVar8 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar8 + 0x10) < 1) &&
         (*(longlong *)(lVar8 + 0x28) != *(longlong *)(lVar8 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar8 + 0x30) = *(undefined8 *)(lVar8 + 0x28);
      }
      *(int *)(lVar8 + 0x10) = *(int *)(lVar8 + 0x10) + 1;
      local_7b0 = 0;
      plStack_7a8 = (longlong *)0x0;
      local_7d8 = *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x28);
      FUN_1400c5a30(*(undefined8 *)(param_1 + 0xe8),&local_7b0,local_30,
                    **(undefined4 **)(*(longlong *)(param_1 + 0xf8) + 0x130));
      lVar8 = *(longlong *)(param_1 + 0xf8);
      if (*(longlong *)(lVar8 + 0xf0) != *(longlong *)(lVar8 + 0xf8)) {
        FUN_140020260();
        *(undefined8 *)(lVar8 + 0xf8) = *(undefined8 *)(lVar8 + 0xf0);
      }
      lVar8 = *(longlong *)(param_1 + 0xf8);
      plVar6 = *(longlong **)(lVar8 + 0xf8);
      if (plVar6 == *(longlong **)(lVar8 + 0x100)) {
        FUN_1400209b0(lVar8 + 0xf0,plVar6,&local_7b0);
      }
      else {
        *plVar6 = 0;
        plVar6[1] = 0;
        if (plStack_7a8 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_7a8 + 1) = (int)plStack_7a8[1] + 1;
          UNLOCK();
        }
        *plVar6 = local_7b0;
        plVar6[1] = (longlong)plStack_7a8;
        *(longlong *)(lVar8 + 0xf8) = *(longlong *)(lVar8 + 0xf8) + 0x10;
      }
      plVar5 = plStack_7a8;
      plVar6 = *(longlong **)(local_7b0 + 0x60);
      for (plVar11 = *(longlong **)(local_7b0 + 0x58); plVar11 != plVar6; plVar11 = plVar11 + 2) {
        FUN_1400df670(plVar11,param_1);
        plVar9 = (longlong *)(*plVar11 + 0x58);
        if (*plVar9 != *(longlong *)(*plVar11 + 0x60)) {
          FUN_14004af90(plVar9,FUN_1400df670,param_1);
        }
      }
      lVar8 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if (*(longlong *)(lVar8 + 0x30) - *(longlong *)(lVar8 + 0x28) >> 4 != 0) {
        FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
      }
      FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        plVar6 = plVar5 + 1;
        lVar8 = *plVar6;
        *(int *)plVar6 = (int)*plVar6 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
          (**(code **)*plVar5)(plVar5);
          LOCK();
          piVar1 = (int *)((longlong)plVar5 + 0xc);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
      }
    }
    FUN_14003d690(local_798);
  }
  return 1;
}


