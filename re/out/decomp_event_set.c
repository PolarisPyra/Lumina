=== FUN_1400c8ef0 1400c8ef0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c8ef0(longlong param_1,longlong *param_2,int param_3,undefined8 param_4)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  bool bVar5;
  longlong lVar6;
  undefined8 uVar7;
  longlong *plVar8;
  longlong *plVar9;
  bool bVar10;
  undefined1 auStack_a8 [32];
  undefined4 local_88;
  undefined4 local_78;
  undefined4 uStack_74;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  longlong *local_68;
  undefined8 local_58;
  undefined8 uStack_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  bVar10 = false;
  local_88 = 0;
  if (param_3 == *(int *)(*param_2 + 0x20)) {
    plVar9 = param_2;
  }
  else {
    for (plVar8 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x358);
        plVar8 != *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x360); plVar8 = plVar8 + 2) {
      if (param_3 == *(int *)(*plVar8 + 0x20)) {
        if (plVar8[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar8[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plVar9 = (longlong *)plVar8[1];
        bVar10 = true;
        if (*plVar8 == 0) goto LAB_1400c8f96;
        bVar5 = true;
        goto LAB_1400c8f99;
      }
    }
    bVar10 = true;
    plVar9 = (longlong *)0x0;
  }
LAB_1400c8f96:
  bVar5 = false;
LAB_1400c8f99:
  local_68 = param_2;
  if ((bVar10) && (plVar9 != (longlong *)0x0)) {
    LOCK();
    plVar8 = plVar9 + 1;
    lVar6 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar9)(plVar9);
      LOCK();
      piVar1 = (int *)((longlong)plVar9 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar9 + 8))(plVar9);
      }
    }
  }
  if (bVar5) {
    plVar9 = (longlong *)param_2[1];
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar8 = plVar9 + 1;
      lVar6 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
    uVar7 = 0;
  }
  else {
    local_58 = 0;
    uStack_50 = (longlong *)0x0;
    FUN_1400acf90(param_1 + 0x228,&local_58,*(undefined4 *)(*param_2 + 8));
    lVar6 = local_58;
    if (*(char *)(local_58 + 0x20) == '\0') {
      FUN_140007970(local_58 + 0x10,param_2);
      (**(code **)(*(longlong *)*param_2 + 0x10))((longlong *)*param_2,lVar6 + 0x28);
      *(undefined1 *)(lVar6 + 0x20) = 1;
    }
    *(int *)(*param_2 + 0x20) = param_3;
    *(undefined8 *)(*param_2 + 0x28) = param_4;
    (**(code **)(*(longlong *)*param_2 + 0x10))((longlong *)*param_2,lVar6 + 0x58);
    plVar9 = uStack_50;
    lVar4 = *(longlong *)(param_1 + 400);
    if (uStack_50 != (longlong *)0x0) {
      LOCK();
      *(int *)(uStack_50 + 1) = (int)uStack_50[1] + 1;
      UNLOCK();
    }
    local_78 = (undefined4)local_58;
    uStack_74 = local_58._4_4_;
    uStack_70 = (undefined4)uStack_50;
    uStack_6c = uStack_50._4_4_;
    if ((0 < *(int *)(lVar4 + 0x10)) && (*(char *)(lVar6 + 8) == '\0')) {
      *(undefined1 *)(lVar6 + 8) = 1;
      plVar8 = *(longlong **)(lVar4 + 0x30);
      if (plVar8 == *(longlong **)(lVar4 + 0x38)) {
        FUN_140020c00(lVar4 + 0x28,plVar8,&local_78);
      }
      else {
        *plVar8 = 0;
        plVar8[1] = 0;
        if (uStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(uStack_50 + 1) = (int)uStack_50[1] + 1;
          UNLOCK();
        }
        *plVar8 = lVar6;
        plVar8[1] = (longlong)uStack_50;
        *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
      }
    }
    plVar8 = (longlong *)CONCAT44(uStack_6c,uStack_70);
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar8 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar8)(plVar8);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar8 = plVar9 + 1;
      lVar6 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
    plVar9 = (longlong *)param_2[1];
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar8 = plVar9 + 1;
      lVar6 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
    uVar7 = 1;
  }
  return uVar7;
}


=== FUN_1400c9480 1400c9480

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c9480(longlong param_1,longlong *param_2,int param_3,undefined8 param_4)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  bool bVar5;
  longlong lVar6;
  undefined8 uVar7;
  longlong *plVar8;
  longlong *plVar9;
  bool bVar10;
  undefined1 auStack_a8 [32];
  undefined4 local_88;
  undefined4 local_78;
  undefined4 uStack_74;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  longlong *local_68;
  undefined8 local_58;
  undefined8 uStack_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  bVar10 = false;
  local_88 = 0;
  if (param_3 == *(int *)(*param_2 + 0x20)) {
    plVar9 = param_2;
  }
  else {
    for (plVar8 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x388);
        plVar8 != *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x390); plVar8 = plVar8 + 2) {
      if (param_3 == *(int *)(*plVar8 + 0x20)) {
        if (plVar8[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar8[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plVar9 = (longlong *)plVar8[1];
        bVar10 = true;
        if (*plVar8 == 0) goto LAB_1400c9526;
        bVar5 = true;
        goto LAB_1400c9529;
      }
    }
    bVar10 = true;
    plVar9 = (longlong *)0x0;
  }
LAB_1400c9526:
  bVar5 = false;
LAB_1400c9529:
  local_68 = param_2;
  if ((bVar10) && (plVar9 != (longlong *)0x0)) {
    LOCK();
    plVar8 = plVar9 + 1;
    lVar6 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar9)(plVar9);
      LOCK();
      piVar1 = (int *)((longlong)plVar9 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar9 + 8))(plVar9);
      }
    }
  }
  if (bVar5) {
    plVar9 = (longlong *)param_2[1];
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar8 = plVar9 + 1;
      lVar6 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
    uVar7 = 0;
  }
  else {
    local_58 = 0;
    uStack_50 = (longlong *)0x0;
    FUN_1400acdd0(param_1 + 0x248,&local_58,*(undefined4 *)(*param_2 + 8));
    lVar6 = local_58;
    if (*(char *)(local_58 + 0x20) == '\0') {
      FUN_140007970(local_58 + 0x10,param_2);
      (**(code **)(*(longlong *)*param_2 + 0x10))((longlong *)*param_2,lVar6 + 0x28);
      *(undefined1 *)(lVar6 + 0x20) = 1;
    }
    *(int *)(*param_2 + 0x20) = param_3;
    *(undefined8 *)(*param_2 + 0x28) = param_4;
    (**(code **)(*(longlong *)*param_2 + 0x10))((longlong *)*param_2,lVar6 + 0x58);
    plVar9 = uStack_50;
    lVar4 = *(longlong *)(param_1 + 400);
    if (uStack_50 != (longlong *)0x0) {
      LOCK();
      *(int *)(uStack_50 + 1) = (int)uStack_50[1] + 1;
      UNLOCK();
    }
    local_78 = (undefined4)local_58;
    uStack_74 = local_58._4_4_;
    uStack_70 = (undefined4)uStack_50;
    uStack_6c = uStack_50._4_4_;
    if ((0 < *(int *)(lVar4 + 0x10)) && (*(char *)(lVar6 + 8) == '\0')) {
      *(undefined1 *)(lVar6 + 8) = 1;
      plVar8 = *(longlong **)(lVar4 + 0x30);
      if (plVar8 == *(longlong **)(lVar4 + 0x38)) {
        FUN_140020c00(lVar4 + 0x28,plVar8,&local_78);
      }
      else {
        *plVar8 = 0;
        plVar8[1] = 0;
        if (uStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(uStack_50 + 1) = (int)uStack_50[1] + 1;
          UNLOCK();
        }
        *plVar8 = lVar6;
        plVar8[1] = (longlong)uStack_50;
        *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
      }
    }
    plVar8 = (longlong *)CONCAT44(uStack_6c,uStack_70);
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar8 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar8)(plVar8);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar8 = plVar9 + 1;
      lVar6 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
    plVar9 = (longlong *)param_2[1];
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar8 = plVar9 + 1;
      lVar6 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
    uVar7 = 1;
  }
  return uVar7;
}


