=== FUN_1400a8e30 1400a8e30

void FUN_1400a8e30(undefined8 param_1,undefined8 param_2)

{
  FUN_1400a8b70(param_1,param_1,param_2);
  return;
}


=== FUN_1400a9180 1400a9180

void FUN_1400a9180(undefined8 param_1,undefined8 param_2)

{
  FUN_1400a8e40(param_1,param_1,param_2);
  return;
}


=== FUN_1400a8b70 1400a8b70

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400a8b70(undefined8 param_1,longlong *param_2,longlong param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  int iVar7;
  longlong *plVar8;
  longlong *plVar9;
  bool bVar10;
  undefined1 auStack_88 [32];
  undefined4 local_68;
  undefined4 uStack_64;
  undefined4 uStack_60;
  undefined4 uStack_5c;
  longlong local_58;
  longlong *plStack_50;
  undefined8 local_48;
  undefined8 uStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  lVar4 = *param_2;
  if ((*(uint *)(lVar4 + 0x48) & 1) != 0) {
    if ((*(int *)(lVar4 + 0x24) == 5) || (*(int *)(lVar4 + 0x24) == 8)) {
      if (*(int *)(lVar4 + 0x28) == 1) {
        plVar5 = *(longlong **)(lVar4 + 0x60);
        for (plVar9 = *(longlong **)(lVar4 + 0x58); plVar9 != plVar5; plVar9 = plVar9 + 2) {
          FUN_1400a8e00(plVar9,0);
          plVar8 = (longlong *)(*plVar9 + 0x58);
          if (*plVar8 != *(longlong *)(*plVar9 + 0x60)) {
            FUN_14004af90(plVar8,FUN_1400a8e00,0);
          }
        }
      }
      else {
        *(uint *)(lVar4 + 0x48) = *(uint *)(lVar4 + 0x48) | 2;
      }
    }
    lVar4 = *param_2;
    if ((*(byte *)(lVar4 + 0x48) & 2) != 0) {
      local_58 = 0;
      plStack_50 = (longlong *)0x0;
      lVar6 = *(longlong *)(lVar4 + 0x78);
      if (lVar6 != 0) {
        iVar7 = *(int *)(lVar6 + 8);
        do {
          if (iVar7 == 0) goto LAB_1400a8c4c;
          LOCK();
          iVar3 = *(int *)(lVar6 + 8);
          bVar10 = iVar7 == iVar3;
          if (bVar10) {
            *(int *)(lVar6 + 8) = iVar7 + 1;
          }
          else {
            iVar7 = iVar3;
          }
          UNLOCK();
        } while (!bVar10);
        local_58 = *(longlong *)(lVar4 + 0x70);
        plStack_50 = *(longlong **)(lVar4 + 0x78);
      }
LAB_1400a8c4c:
      plVar5 = plStack_50;
      lVar4 = local_58;
      if (local_58 != 0) {
        local_48 = 0;
        uStack_40 = (longlong *)0x0;
        FUN_1400ad070(*(longlong *)(*(longlong *)(param_3 + 0x68) + 0xe8) + 0x218,&local_48,
                      *(undefined4 *)(*param_2 + 0x20));
        lVar6 = local_48;
        FUN_1400eff70(local_48,param_2);
        *(undefined4 *)(*param_2 + 0x38) = *(undefined4 *)(lVar4 + 0x38);
        FUN_1400f00e0(lVar6,param_2);
        plVar9 = uStack_40;
        lVar4 = *(longlong *)(*(longlong *)(*(longlong *)(param_3 + 0x68) + 0xe8) + 400);
        if (uStack_40 != (longlong *)0x0) {
          LOCK();
          *(int *)(uStack_40 + 1) = (int)uStack_40[1] + 1;
          UNLOCK();
        }
        local_68 = (undefined4)local_48;
        uStack_64 = local_48._4_4_;
        uStack_60 = (undefined4)uStack_40;
        uStack_5c = uStack_40._4_4_;
        if (((lVar6 != 0) && (0 < *(int *)(lVar4 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
          *(undefined1 *)(lVar6 + 8) = 1;
          plVar8 = *(longlong **)(lVar4 + 0x30);
          if (plVar8 == *(longlong **)(lVar4 + 0x38)) {
            FUN_140020c00(lVar4 + 0x28,plVar8,&local_68);
          }
          else {
            *plVar8 = 0;
            plVar8[1] = 0;
            if (uStack_40 != (longlong *)0x0) {
              LOCK();
              *(int *)(uStack_40 + 1) = (int)uStack_40[1] + 1;
              UNLOCK();
            }
            *plVar8 = lVar6;
            plVar8[1] = (longlong)uStack_40;
            *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
          }
        }
        plVar8 = (longlong *)CONCAT44(uStack_5c,uStack_60);
        if (plVar8 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar8 + 1;
          lVar4 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar4 == 1) {
            (**(code **)*plVar8)(plVar8);
            LOCK();
            piVar2 = (int *)((longlong)plVar8 + 0xc);
            iVar7 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar8 + 8))(plVar8);
            }
          }
        }
        if (plVar9 != (longlong *)0x0) {
          LOCK();
          plVar8 = plVar9 + 1;
          lVar4 = *plVar8;
          *(int *)plVar8 = (int)*plVar8 + -1;
          UNLOCK();
          if ((int)lVar4 == 1) {
            (**(code **)*plVar9)(plVar9);
            LOCK();
            piVar2 = (int *)((longlong)plVar9 + 0xc);
            iVar7 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar9 + 8))(plVar9);
            }
          }
        }
      }
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        plVar9 = plVar5 + 1;
        lVar4 = *plVar9;
        *(int *)plVar9 = (int)*plVar9 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar5)(plVar5);
          LOCK();
          piVar2 = (int *)((longlong)plVar5 + 0xc);
          iVar7 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
      }
    }
    *(uint *)(*param_2 + 0x48) = *(uint *)(*param_2 + 0x48) & 0xfffffffc;
  }
  return;
}


=== FUN_1400a8e40 1400a8e40

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400a8e40(undefined8 param_1,longlong *param_2,longlong param_3)

{
  uint *puVar1;
  int *piVar2;
  longlong *plVar3;
  int iVar4;
  longlong lVar5;
  undefined8 *puVar6;
  int iVar7;
  longlong *plVar8;
  longlong *plVar9;
  ulonglong uVar10;
  longlong *plVar11;
  longlong lVar12;
  bool bVar13;
  undefined1 auStack_98 [32];
  undefined1 local_78;
  longlong *local_70;
  longlong *plStack_68;
  undefined8 local_60;
  longlong local_58;
  longlong *plStack_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  if (**(char **)(param_3 + 8) != '\0') {
    puVar1 = (uint *)(*param_2 + 0x48);
    *puVar1 = *puVar1 & 0xfffffffb;
    return;
  }
  lVar12 = *(longlong *)(*param_2 + 0x78);
  if ((lVar12 == 0) || (*(int *)(lVar12 + 8) == 0)) {
    *(undefined1 *)(param_3 + 0x10) = 0;
  }
  if ((*(char *)(param_3 + 0x10) == '\0') && ((*(byte *)(*param_2 + 0x48) & 4) == 0)) {
    return;
  }
  *(undefined1 *)(param_3 + 0x10) = 1;
  *(uint *)(*param_2 + 0x48) = *(uint *)(*param_2 + 0x48) & 0xfffffffb;
  lVar12 = *param_2;
  local_58 = 0;
  plStack_50 = (longlong *)0x0;
  lVar5 = *(longlong *)(lVar12 + 0x78);
  if (lVar5 != 0) {
    iVar7 = *(int *)(lVar5 + 8);
    do {
      if (iVar7 == 0) goto LAB_1400a8eea;
      LOCK();
      iVar4 = *(int *)(lVar5 + 8);
      bVar13 = iVar7 == iVar4;
      if (bVar13) {
        *(int *)(lVar5 + 8) = iVar7 + 1;
      }
      else {
        iVar7 = iVar4;
      }
      UNLOCK();
    } while (!bVar13);
    local_58 = *(longlong *)(lVar12 + 0x70);
    plStack_50 = *(longlong **)(lVar12 + 0x78);
  }
LAB_1400a8eea:
  plVar8 = plStack_50;
  plVar11 = plStack_50;
  lVar12 = local_58;
  plVar9 = plStack_50;
  if (local_58 == 0) {
    if (param_2[1] != 0) {
      LOCK();
      piVar2 = (int *)(param_2[1] + 8);
      *piVar2 = *piVar2 + 1;
      UNLOCK();
    }
    lVar12 = *param_2;
    plVar11 = (longlong *)param_2[1];
    local_58 = lVar12;
    plVar9 = plVar11;
    if (plStack_50 != (longlong *)0x0) {
      LOCK();
      plVar3 = plStack_50 + 1;
      lVar5 = *plVar3;
      *(int *)plVar3 = (int)*plVar3 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        puVar6 = (undefined8 *)*plStack_50;
        plStack_50 = plVar11;
        (*(code *)*puVar6)(plVar8);
        LOCK();
        piVar2 = (int *)((longlong)plVar8 + 0xc);
        iVar7 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        plVar9 = plStack_50;
        if (iVar7 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
          plVar9 = plStack_50;
        }
      }
    }
  }
  plStack_50 = plVar9;
  plVar8 = *(longlong **)(lVar12 + 0x58);
  plVar9 = *(longlong **)(lVar12 + 0x60);
  if (plVar8 == plVar9) goto LAB_1400a911d;
  iVar7 = *(int *)(lVar12 + 0x4c);
  lVar5 = plVar9[-2];
  iVar4 = *(int *)(lVar5 + 0x4c);
  if ((iVar4 < iVar7) || ((*(int *)(lVar12 + 0x24) == *(int *)(lVar5 + 0x24) && (iVar7 == iVar4))))
  {
    **(undefined1 **)(param_3 + 8) = 1;
    goto LAB_1400a911d;
  }
  if (plVar8 != plVar9 + -2) {
    do {
      if ((*(int *)(*plVar8 + 0x4c) <= iVar7) || (iVar4 <= *(int *)(*plVar8 + 0x4c))) {
        **(undefined1 **)(param_3 + 8) = 1;
        break;
      }
      plVar8 = plVar8 + 2;
    } while (plVar8 != plVar9 + -2);
  }
  if (**(char **)(param_3 + 8) != '\0') goto LAB_1400a911d;
  local_70 = (longlong *)0x0;
  plStack_68 = (longlong *)0x0;
  local_60 = 0;
  uVar10 = *(longlong *)(lVar12 + 0x60) - *(longlong *)(lVar12 + 0x58) >> 4;
  if (uVar10 != 0) {
    if (0xfffffffffffffff < uVar10) {
                    /* WARNING: Subroutine does not return */
      FUN_1400092c0();
    }
    FUN_1400092e0(&local_70);
    plVar8 = *(longlong **)(lVar12 + 0x60);
    plVar9 = *(longlong **)(lVar12 + 0x58);
    plStack_68 = local_70;
    if (plVar9 != plVar8) {
      do {
        *plStack_68 = 0;
        plStack_68[1] = 0;
        if (plVar9[1] != 0) {
          LOCK();
          piVar2 = (int *)(plVar9[1] + 8);
          *piVar2 = *piVar2 + 1;
          UNLOCK();
        }
        *plStack_68 = *plVar9;
        plStack_68[1] = plVar9[1];
        plStack_68 = plStack_68 + 2;
        plVar9 = plVar9 + 2;
      } while (plVar9 != plVar8);
    }
  }
  if (*(int *)(lVar12 + 0x24) == 7) {
LAB_1400a90e0:
    if ((longlong **)(lVar12 + 0x58) != &local_70) {
      FUN_1400adab0((longlong **)(lVar12 + 0x58),local_70,
                    (longlong)plStack_68 - (longlong)local_70 >> 4);
    }
    puVar1 = (uint *)(*(longlong *)(*(longlong *)(lVar12 + 0x60) + -0x10) + 0x48);
    *puVar1 = *puVar1 | 4;
  }
  else {
    FUN_14004d120(local_70,plStack_68,(longlong)plStack_68 - (longlong)local_70 >> 4,local_78);
    if (((*(int *)(*param_2 + 0x24) - 6U & 0xfffffffc) != 0) || (*(int *)(*param_2 + 0x24) == 7))
    goto LAB_1400a90e0;
    if (local_70 != plStack_68) {
      plVar8 = local_70;
      do {
        lVar5 = *plVar8;
        if (*(int *)(lVar5 + 0x4c) == iVar7) {
          **(undefined1 **)(param_3 + 8) = 1;
          break;
        }
        plVar8 = plVar8 + 2;
        iVar7 = *(int *)(lVar5 + 0x4c);
      } while (plVar8 != plStack_68);
    }
    if (**(char **)(param_3 + 8) == '\0') goto LAB_1400a90e0;
  }
  FUN_1400201d0(&local_70);
LAB_1400a911d:
  if (plVar11 != (longlong *)0x0) {
    LOCK();
    plVar8 = plVar11 + 1;
    lVar12 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar12 == 1) {
      (**(code **)*plVar11)(plVar11);
      LOCK();
      piVar2 = (int *)((longlong)plVar11 + 0xc);
      iVar7 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar11 + 8))(plVar11);
      }
    }
  }
  return;
}


=== FUN_1400a8e00 1400a8e00

void FUN_1400a8e00(longlong *param_1)

{
  int iVar1;
  longlong lVar2;
  
  lVar2 = *param_1;
  iVar1 = *(int *)(lVar2 + 0x24);
  if ((((iVar1 - 5U & 0xfffffffc) == 0) && (iVar1 != 6)) ||
     ((iVar1 == 9 && (*(int *)(lVar2 + 0x28) == 1)))) {
    *(uint *)(lVar2 + 0x48) = *(uint *)(lVar2 + 0x48) | 3;
  }
  return;
}


=== FUN_14004af90 14004af90

void FUN_14004af90(undefined8 *param_1,code *param_2,undefined8 param_3)

{
  longlong *plVar1;
  longlong *plVar2;
  longlong *plVar3;
  
  plVar1 = (longlong *)param_1[1];
  for (plVar3 = (longlong *)*param_1; plVar3 != plVar1; plVar3 = plVar3 + 2) {
    (*param_2)(plVar3,param_3);
    plVar2 = (longlong *)(*plVar3 + 0x58);
    if (*plVar2 != *(longlong *)(*plVar3 + 0x60)) {
      FUN_14004af90(plVar2,param_2,param_3);
    }
  }
  return;
}


=== FUN_14004d120 14004d120

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14004d120(longlong *param_1,undefined8 *param_2,longlong param_3,undefined1 param_4)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  longlong *plVar6;
  longlong lVar7;
  ulonglong uVar8;
  undefined8 *puVar9;
  longlong lVar10;
  longlong lVar11;
  undefined1 auStack_88 [32];
  undefined1 local_68;
  undefined8 *local_58;
  longlong *local_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  uVar8 = (longlong)param_2 - (longlong)param_1;
  while( true ) {
    if ((longlong)(uVar8 & 0xfffffffffffffff0) < 0x201) {
      FUN_14004dfb0(param_1,param_2);
      return;
    }
    if (param_3 < 1) break;
    FUN_14004e130(&local_58,param_1,param_2,param_4);
    plVar6 = local_50;
    puVar9 = local_58;
    param_3 = (param_3 >> 1) + (param_3 >> 2);
    if ((longlong)((longlong)local_58 - (longlong)param_1 & 0xfffffffffffffff0U) <
        (longlong)((longlong)param_2 - (longlong)local_50 & 0xfffffffffffffff0U)) {
      FUN_14004d120(param_1,local_58,param_3,param_4);
      puVar9 = param_2;
      param_1 = plVar6;
    }
    else {
      FUN_14004d120(local_50,param_2,param_3,param_4);
    }
    uVar8 = (longlong)puVar9 - (longlong)param_1;
    param_2 = puVar9;
  }
  lVar10 = (longlong)param_2 - (longlong)param_1 >> 4;
  lVar11 = (longlong)param_2 - (longlong)param_1 >> 5;
  if (0 < lVar11) {
    puVar9 = param_1 + lVar11 * 2 + -1;
    do {
      local_58 = (undefined8 *)puVar9[-1];
      lVar11 = lVar11 + -1;
      local_50 = (longlong *)*puVar9;
      puVar9[-1] = 0;
      *puVar9 = 0;
      local_68 = param_4;
      FUN_14004ef80(param_1,lVar11,lVar10,&local_58);
      plVar6 = local_50;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar1 = local_50 + 1;
        lVar7 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar7 == 1) {
          (**(code **)*local_50)(local_50);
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
      puVar9 = puVar9 + -2;
    } while (0 < lVar11);
  }
  if (lVar10 < 2) {
    return;
  }
  do {
    puVar9 = param_2 + -2;
    local_58 = (undefined8 *)*puVar9;
    *puVar9 = 0;
    local_50 = (longlong *)param_2[-1];
    param_2[-1] = 0;
    uVar4 = param_1[1];
    param_1[1] = 0;
    uVar5 = *param_1;
    *param_1 = 0;
    plVar6 = (longlong *)param_2[-1];
    *puVar9 = uVar5;
    param_2[-1] = uVar4;
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar6 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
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
    local_68 = param_4;
    FUN_14004ef80(param_1,0,(longlong)puVar9 - (longlong)param_1 >> 4,&local_58);
    plVar6 = local_50;
    if (local_50 != (longlong *)0x0) {
      LOCK();
      plVar1 = local_50 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*local_50)(local_50);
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
    param_2 = puVar9;
  } while (0x1f < (longlong)((longlong)puVar9 - (longlong)param_1 & 0xfffffffffffffff0U));
  return;
}


