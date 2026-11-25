=== FUN_1400c7920 1400c7920

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c7920(longlong param_1,longlong *param_2,undefined4 param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined1 auStack_68 [32];
  undefined4 local_48;
  undefined4 uStack_44;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  undefined8 local_38;
  undefined8 uStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_38 = 0;
  uStack_30 = (longlong *)0x0;
  FUN_1400ad070(param_1 + 0x218,&local_38,*(undefined4 *)(*param_2 + 0x20));
  lVar6 = local_38;
  FUN_1400eff70(local_38,param_2);
  *(undefined4 *)(*param_2 + 0x44) = param_3;
  FUN_1400f00e0(lVar6,param_2);
  plVar7 = uStack_30;
  lVar4 = *(longlong *)(param_1 + 400);
  if (uStack_30 != (longlong *)0x0) {
    LOCK();
    *(int *)(uStack_30 + 1) = (int)uStack_30[1] + 1;
    UNLOCK();
  }
  local_48 = (undefined4)local_38;
  uStack_44 = local_38._4_4_;
  uStack_40 = (undefined4)uStack_30;
  uStack_3c = uStack_30._4_4_;
  if (((lVar6 != 0) && (0 < *(int *)(lVar4 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
    *(undefined1 *)(lVar6 + 8) = 1;
    plVar5 = *(longlong **)(lVar4 + 0x30);
    if (plVar5 == *(longlong **)(lVar4 + 0x38)) {
      FUN_140020c00(lVar4 + 0x28,plVar5,&local_48);
    }
    else {
      *plVar5 = 0;
      plVar5[1] = 0;
      if (uStack_30 != (longlong *)0x0) {
        LOCK();
        *(int *)(uStack_30 + 1) = (int)uStack_30[1] + 1;
        UNLOCK();
      }
      *plVar5 = lVar6;
      plVar5[1] = (longlong)uStack_30;
      *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
    }
  }
  plVar5 = (longlong *)CONCAT44(uStack_3c,uStack_40);
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar5 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar5 = plVar7 + 1;
    lVar4 = *plVar5;
    *(int *)plVar5 = (int)*plVar5 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar2 = (int *)((longlong)plVar7 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return 1;
}


=== FUN_1400c7520 1400c7520

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c7520(longlong param_1,longlong *param_2,undefined4 param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined8 uVar7;
  longlong *plVar8;
  int iVar9;
  bool bVar10;
  undefined1 auStack_a8 [32];
  longlong local_88;
  longlong *plStack_80;
  longlong *local_78;
  longlong *plStack_70;
  undefined8 local_68;
  longlong local_58;
  longlong *plStack_50;
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  local_48 = 0;
  plStack_40 = (longlong *)0x0;
  FUN_1400ad070(param_1 + 0x218,&local_48,*(undefined4 *)(*param_2 + 0x20));
  lVar6 = local_48;
  FUN_1400eff70(local_48,param_2);
  *(undefined4 *)(*param_2 + 0x28) = param_3;
  FUN_1400f00e0(lVar6,param_2);
  plVar8 = plStack_40;
  lVar4 = *(longlong *)(param_1 + 400);
  if (plStack_40 != (longlong *)0x0) {
    LOCK();
    *(int *)(plStack_40 + 1) = (int)plStack_40[1] + 1;
    UNLOCK();
  }
  local_58 = local_48;
  plStack_50 = plStack_40;
  if (((lVar6 != 0) && (0 < *(int *)(lVar4 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
    *(undefined1 *)(lVar6 + 8) = 1;
    plVar5 = *(longlong **)(lVar4 + 0x30);
    if (plVar5 == *(longlong **)(lVar4 + 0x38)) {
      FUN_140020c00(lVar4 + 0x28,plVar5,&local_58);
    }
    else {
      *plVar5 = 0;
      plVar5[1] = 0;
      if (plStack_40 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_40 + 1) = (int)plStack_40[1] + 1;
        UNLOCK();
      }
      *plVar5 = lVar6;
      plVar5[1] = (longlong)plStack_40;
      *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
    }
  }
  plVar5 = plStack_50;
  if (plStack_50 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_50 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plStack_50)(plStack_50);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar9 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar9 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  lVar4 = *param_2;
  local_58 = 0;
  plStack_50 = (longlong *)0x0;
  lVar6 = *(longlong *)(lVar4 + 0x78);
  if (lVar6 != 0) {
    iVar9 = *(int *)(lVar6 + 8);
    do {
      if (iVar9 == 0) goto LAB_1400c7677;
      LOCK();
      iVar3 = *(int *)(lVar6 + 8);
      bVar10 = iVar9 == iVar3;
      if (bVar10) {
        *(int *)(lVar6 + 8) = iVar9 + 1;
      }
      else {
        iVar9 = iVar3;
      }
      UNLOCK();
    } while (!bVar10);
    local_58 = *(longlong *)(lVar4 + 0x70);
    plStack_50 = *(longlong **)(lVar4 + 0x78);
  }
LAB_1400c7677:
  plVar5 = plStack_50;
  if (local_58 != 0) {
    uVar7 = *(undefined8 *)(param_1 + 0x180);
    if (plStack_50 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
      UNLOCK();
    }
    local_78 = (longlong *)0x0;
    plStack_70 = (longlong *)0x0;
    local_68 = 0;
    local_88 = local_58;
    plStack_80 = plStack_50;
    FUN_1400adcc0(&local_78,1);
    *local_78 = 0;
    local_78[1] = 0;
    if (plStack_80 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
      UNLOCK();
    }
    *local_78 = local_88;
    local_78[1] = (longlong)plStack_80;
    plStack_70 = local_78 + 2;
    FUN_140048f50(uVar7,&local_78);
    FUN_1400201d0(&local_78);
    _eh_vector_destructor_iterator_(&local_88,0x10,1,FUN_1400048c0);
  }
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar5 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar9 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar9 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    plVar5 = plVar8 + 1;
    lVar4 = *plVar5;
    *(int *)plVar5 = (int)*plVar5 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar8)(plVar8);
      LOCK();
      piVar2 = (int *)((longlong)plVar8 + 0xc);
      iVar9 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar9 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
  }
  return 1;
}


