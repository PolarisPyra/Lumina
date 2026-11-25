=== FUN_1400c4ff0 1400c4ff0

undefined8 FUN_1400c4ff0(undefined8 param_1,longlong *param_2,int param_3)

{
  longlong lVar1;
  longlong *plVar2;
  char cVar3;
  undefined8 uVar4;
  longlong *plVar5;
  
  lVar1 = *param_2;
  if (lVar1 == 0) {
LAB_1400c5047:
    uVar4 = 0;
  }
  else {
    plVar2 = *(longlong **)(lVar1 + 0x60);
    for (plVar5 = *(longlong **)(lVar1 + 0x58); plVar5 != plVar2; plVar5 = plVar5 + 2) {
      if ((*(int *)(*plVar5 + 0x4c) <= param_3) ||
         (cVar3 = FUN_1400c4ff0(param_1,plVar5,param_3), cVar3 == '\0')) goto LAB_1400c5047;
    }
    uVar4 = 1;
  }
  return uVar4;
}


=== FUN_1400c4ef0 1400c4ef0

undefined8 FUN_1400c4ef0(longlong param_1,longlong *param_2,int param_3,int param_4,int param_5)

{
  char cVar1;
  longlong lVar2;
  longlong *plVar3;
  char cVar4;
  undefined8 uVar5;
  longlong *plVar6;
  int iVar7;
  
  lVar2 = *param_2;
  if (lVar2 == 0) {
LAB_1400c4fca:
    uVar5 = 0;
  }
  else {
    plVar6 = *(longlong **)(lVar2 + 0x58);
    plVar3 = *(longlong **)(lVar2 + 0x60);
    cVar1 = *(char *)(*(longlong *)(param_1 + 0x180) + 0xc);
    iVar7 = 0x20;
    if (cVar1 == '\0') {
      iVar7 = 0x10;
    }
    for (; plVar6 != plVar3; plVar6 = plVar6 + 2) {
      lVar2 = *plVar6;
      if ((((*(int *)(lVar2 + 0x38) + param_3 < (int)(-(uint)(cVar1 != '\0') & 0xfffffff0)) ||
           (0xf < (uint)(param_4 + -1 + *(int *)(lVar2 + 0x3c)))) ||
          (iVar7 < *(int *)(lVar2 + 0x3c) + *(int *)(lVar2 + 0x38) + param_3 + param_4)) ||
         (((*(int *)(lVar2 + 0x24) - 8U < 3 && (0x168 < (uint)(*(int *)(lVar2 + 0x40) + param_5)))
          || (cVar4 = FUN_1400c4ef0(param_1,plVar6,param_3,param_4,param_5), cVar4 == '\0'))))
      goto LAB_1400c4fca;
    }
    uVar5 = 1;
  }
  return uVar5;
}


=== FUN_1400c5060 1400c5060

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400c5060(longlong param_1,longlong *param_2,int param_3,int param_4,int param_5,
                  int param_6)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong *plVar9;
  undefined1 auStack_b8 [32];
  int local_98;
  int local_90;
  int local_88;
  undefined4 local_78;
  undefined4 uStack_74;
  undefined4 uStack_70;
  undefined4 uStack_6c;
  undefined8 local_68;
  undefined8 uStack_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  plVar4 = *(longlong **)(*param_2 + 0x60);
  for (plVar9 = *(longlong **)(*param_2 + 0x58); plVar9 != plVar4; plVar9 = plVar9 + 2) {
    local_68 = 0;
    uStack_60 = (longlong *)0x0;
    local_88 = param_4;
    FUN_1400ad070(param_1 + 0x218,&local_68,*(undefined4 *)(*plVar9 + 0x20));
    lVar7 = local_68;
    FUN_1400eff70(local_68,plVar9);
    *(int *)(*plVar9 + 0x38) = *(int *)(*plVar9 + 0x38) + param_3;
    *(int *)(*plVar9 + 0x4c) = *(int *)(*plVar9 + 0x4c) + param_4;
    *(int *)(*plVar9 + 0x3c) = *(int *)(*plVar9 + 0x3c) + param_5;
    *(int *)(*plVar9 + 0x40) = *(int *)(*plVar9 + 0x40) + param_6;
    FUN_1400f00e0(lVar7,plVar9);
    plVar8 = uStack_60;
    lVar5 = *(longlong *)(param_1 + 400);
    if (uStack_60 != (longlong *)0x0) {
      LOCK();
      *(int *)(uStack_60 + 1) = (int)uStack_60[1] + 1;
      UNLOCK();
    }
    local_78 = (undefined4)local_68;
    uStack_74 = local_68._4_4_;
    uStack_70 = (undefined4)uStack_60;
    uStack_6c = uStack_60._4_4_;
    if (((lVar7 != 0) && (0 < *(int *)(lVar5 + 0x10))) && (*(char *)(lVar7 + 8) == '\0')) {
      *(undefined1 *)(lVar7 + 8) = 1;
      plVar6 = *(longlong **)(lVar5 + 0x30);
      if (plVar6 == *(longlong **)(lVar5 + 0x38)) {
        FUN_140020c00(lVar5 + 0x28,plVar6,&local_78);
      }
      else {
        *plVar6 = 0;
        plVar6[1] = 0;
        if (uStack_60 != (longlong *)0x0) {
          LOCK();
          *(int *)(uStack_60 + 1) = (int)uStack_60[1] + 1;
          UNLOCK();
        }
        *plVar6 = lVar7;
        plVar6[1] = (longlong)uStack_60;
        *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
      }
    }
    plVar6 = (longlong *)CONCAT44(uStack_6c,uStack_70);
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar6 + 1;
      lVar5 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar6)(plVar6);
        LOCK();
        piVar2 = (int *)((longlong)plVar6 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    local_90 = param_6;
    local_98 = param_5;
    FUN_1400c5060(param_1,plVar9,param_3,local_88);
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      plVar6 = plVar8 + 1;
      lVar5 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar8)(plVar8);
        LOCK();
        piVar2 = (int *)((longlong)plVar8 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
    param_4 = local_88;
  }
  return;
}


