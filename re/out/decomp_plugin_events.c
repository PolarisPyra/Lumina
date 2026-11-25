=== FUN_1400d7d80 1400d7d80

undefined8 FUN_1400d7d80(undefined8 *param_1,longlong *param_2,undefined8 *param_3)

{
  longlong lVar1;
  
  if ((param_3 == (undefined8 *)0x0) ||
     (((lVar1 = *param_2, lVar1 != DAT_140349030 && (lVar1 != DAT_140348fd0)) &&
      (lVar1 != DAT_140348f90)))) {
    return 0;
  }
  *param_3 = param_1;
  (**(code **)*param_1)();
  return 1;
}


=== FUN_1400d63b0 1400d63b0

undefined4 FUN_1400d63b0(longlong param_1)

{
  return *(undefined4 *)(*(longlong *)(param_1 + 8) + 8);
}


=== FUN_1400d7dc0 1400d7dc0

void FUN_1400d7dc0(longlong param_1,undefined4 *param_2)

{
  if (param_2 != (undefined4 *)0x0) {
    *param_2 = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x20);
    param_2[1] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x24);
    param_2[2] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x28);
  }
  return;
}


=== FUN_1400d7df0 1400d7df0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d7df0(longlong param_1,undefined4 *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined1 auStack_58 [32];
  undefined4 local_38;
  undefined4 uStack_34;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  undefined8 local_28;
  undefined8 uStack_20;
  ulonglong local_18;
  
  if (param_2 != (undefined4 *)0x0) {
    local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
    local_28 = 0;
    uStack_20 = (longlong *)0x0;
    FUN_1400d3ab0(&local_28);
    lVar6 = local_28;
    FUN_1400accf0(local_28,param_1 + 8);
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x20) = *param_2;
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x24) = param_2[1];
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x28) = param_2[2];
    (**(code **)(**(longlong **)(param_1 + 8) + 0x10))(*(longlong **)(param_1 + 8),lVar6 + 0x58);
    plVar7 = uStack_20;
    lVar4 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
    if (uStack_20 != (longlong *)0x0) {
      LOCK();
      *(int *)(uStack_20 + 1) = (int)uStack_20[1] + 1;
      UNLOCK();
    }
    local_38 = (undefined4)local_28;
    uStack_34 = local_28._4_4_;
    uStack_30 = (undefined4)uStack_20;
    uStack_2c = uStack_20._4_4_;
    if (((lVar6 != 0) && (0 < *(int *)(lVar4 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
      *(undefined1 *)(lVar6 + 8) = 1;
      plVar5 = *(longlong **)(lVar4 + 0x30);
      if (plVar5 == *(longlong **)(lVar4 + 0x38)) {
        FUN_140020c00(lVar4 + 0x28,plVar5,&local_38);
      }
      else {
        *plVar5 = 0;
        plVar5[1] = 0;
        if (uStack_20 != (longlong *)0x0) {
          LOCK();
          *(int *)(uStack_20 + 1) = (int)uStack_20[1] + 1;
          UNLOCK();
        }
        *plVar5 = lVar6;
        plVar5[1] = (longlong)uStack_20;
        *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
      }
    }
    plVar5 = (longlong *)CONCAT44(uStack_2c,uStack_30);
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
  }
  return;
}


=== FUN_1400d7f70 1400d7f70

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d7f70(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  longlong *plVar4;
  code *pcVar5;
  longlong lVar6;
  int iVar7;
  undefined8 *puVar8;
  undefined1 auStack_a8 [32];
  undefined4 local_88;
  longlong *local_78;
  longlong *plStack_70;
  undefined1 local_68 [8];
  longlong *local_60;
  longlong *local_58;
  longlong *plStack_50;
  longlong *local_48;
  ulonglong local_40;
  
  if (param_2 != (longlong *)0x0) {
    local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
    local_48 = (longlong *)0x0;
    iVar7 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348f90,&local_48);
    if (iVar7 != 0) {
      local_58 = (longlong *)0x0;
      iVar7 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348fd0,&local_58);
      if (iVar7 == 0) {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
      }
      else {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
        local_58 = (longlong *)0x0;
        plStack_50 = (longlong *)0x0;
        FUN_1400d3ab0(&local_58);
        plVar3 = local_58;
        FUN_1400accf0(local_58,param_1 + 8);
        plVar4 = *(longlong **)(param_1 + 8);
        pcVar5 = *(code **)(*plVar4 + 8);
        puVar8 = (undefined8 *)(**(code **)(*local_48 + 0x40))(local_48,local_68);
        local_88 = 0;
        local_78 = (longlong *)
                   FUN_1402cebe8(*puVar8,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniChartEventBeatChange::RTTI_Type_Descriptor);
        if (local_78 == (longlong *)0x0) {
          local_78 = (longlong *)0x0;
          plStack_70 = (longlong *)0x0;
        }
        else {
          plStack_70 = (longlong *)puVar8[1];
          *puVar8 = 0;
          puVar8[1] = 0;
        }
        plVar2 = plStack_70;
        (*pcVar5)(plVar4,local_78);
        if (plVar2 != (longlong *)0x0) {
          LOCK();
          plVar4 = plVar2 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar2)(plVar2);
            LOCK();
            piVar1 = (int *)((longlong)plVar2 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar2 + 8))(plVar2);
            }
          }
        }
        if (local_60 != (longlong *)0x0) {
          LOCK();
          plVar4 = local_60 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*local_60)(local_60);
            LOCK();
            piVar1 = (int *)((longlong)local_60 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*local_60 + 8))(local_60);
            }
          }
        }
        (**(code **)(**(longlong **)(param_1 + 8) + 0x10))(*(longlong **)(param_1 + 8),plVar3 + 0xb)
        ;
        plVar4 = plStack_50;
        lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
        if (plStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
          UNLOCK();
        }
        local_78 = local_58;
        plStack_70 = plStack_50;
        if (((plVar3 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) &&
           ((char)plVar3[1] == '\0')) {
          *(undefined1 *)(plVar3 + 1) = 1;
          puVar8 = *(undefined8 **)(lVar6 + 0x30);
          if (puVar8 == *(undefined8 **)(lVar6 + 0x38)) {
            FUN_140020c00(lVar6 + 0x28,puVar8,&local_78);
          }
          else {
            *puVar8 = 0;
            puVar8[1] = 0;
            if (plStack_50 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
              UNLOCK();
            }
            *puVar8 = plVar3;
            puVar8[1] = plStack_50;
            *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
          }
        }
        plVar3 = plStack_70;
        if (plStack_70 != (longlong *)0x0) {
          LOCK();
          plVar2 = plStack_70 + 1;
          lVar6 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_70)(plStack_70);
            LOCK();
            piVar1 = (int *)((longlong)plVar3 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar3 + 8))(plVar3);
            }
          }
        }
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar3 = plVar4 + 1;
          lVar6 = *plVar3;
          *(int *)plVar3 = (int)*plVar3 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar1 = (int *)((longlong)plVar4 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
      }
    }
    if (local_48 != (longlong *)0x0) {
      (**(code **)(*local_48 + 8))();
    }
  }
  return;
}


=== FUN_1400d8230 1400d8230

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d8230(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  int iVar8;
  undefined8 *puVar9;
  undefined1 auStack_98 [32];
  undefined4 local_78;
  longlong *local_68;
  longlong *plStack_60;
  longlong *local_58;
  longlong *plStack_50;
  longlong *local_48;
  longlong *local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  if (param_2 != (longlong *)0x0) {
    local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
    local_48 = (longlong *)0x0;
    iVar8 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348f90,&local_48);
    if (iVar8 != 0) {
      local_58 = (longlong *)0x0;
      iVar8 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348fd0,&local_58);
      if (iVar8 == 0) {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
      }
      else {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
        local_40 = (longlong *)0x0;
        plStack_38 = (longlong *)0x0;
        puVar9 = (undefined8 *)(**(code **)(*local_48 + 0x40))(local_48,&local_68);
        local_78 = 0;
        local_40 = (longlong *)
                   FUN_1402cebe8(*puVar9,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniChartEventBeatChange::RTTI_Type_Descriptor);
        if (local_40 == (longlong *)0x0) {
          local_40 = (longlong *)0x0;
          plStack_38 = (longlong *)0x0;
        }
        else {
          plStack_38 = (longlong *)puVar9[1];
          *puVar9 = 0;
          puVar9[1] = 0;
        }
        plVar7 = plStack_38;
        plVar4 = local_40;
        if (plStack_60 != (longlong *)0x0) {
          LOCK();
          plVar1 = plStack_60 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_60)(plStack_60);
            LOCK();
            piVar2 = (int *)((longlong)plStack_60 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plStack_60 + 8))(plStack_60);
            }
          }
        }
        local_58 = (longlong *)0x0;
        plStack_50 = (longlong *)0x0;
        FUN_1400d3ab0(&local_58);
        plVar1 = local_58;
        if ((char)local_58[4] == '\0') {
          if (plVar7 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
            UNLOCK();
          }
          local_58[2] = (longlong)plVar4;
          plVar5 = (longlong *)local_58[3];
          local_58[3] = (longlong)plVar7;
          if (plVar5 != (longlong *)0x0) {
            LOCK();
            plVar3 = plVar5 + 1;
            lVar6 = *plVar3;
            *(int *)plVar3 = (int)*plVar3 + -1;
            UNLOCK();
            if ((int)lVar6 == 1) {
              (**(code **)*plVar5)(plVar5);
              LOCK();
              piVar2 = (int *)((longlong)plVar5 + 0xc);
              iVar8 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5);
              }
            }
          }
          (**(code **)(*plVar4 + 0x10))(plVar4,plVar1 + 5);
          *(undefined1 *)(plVar1 + 4) = 1;
        }
        (**(code **)(**(longlong **)(param_1 + 8) + 0x10))(*(longlong **)(param_1 + 8),plVar4);
        (**(code **)(*plVar4 + 0x10))(plVar4,plVar1 + 0xb);
        plVar4 = plStack_50;
        lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
        if (plStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
          UNLOCK();
        }
        local_68 = local_58;
        plStack_60 = plStack_50;
        if ((0 < *(int *)(lVar6 + 0x10)) && ((char)plVar1[1] == '\0')) {
          *(undefined1 *)(plVar1 + 1) = 1;
          puVar9 = *(undefined8 **)(lVar6 + 0x30);
          if (puVar9 == *(undefined8 **)(lVar6 + 0x38)) {
            FUN_140020c00(lVar6 + 0x28,puVar9,&local_68);
          }
          else {
            *puVar9 = 0;
            puVar9[1] = 0;
            if (plStack_50 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
              UNLOCK();
            }
            *puVar9 = plVar1;
            puVar9[1] = plStack_50;
            *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
          }
        }
        plVar1 = plStack_60;
        if (plStack_60 != (longlong *)0x0) {
          LOCK();
          plVar5 = plStack_60 + 1;
          lVar6 = *plVar5;
          *(int *)plVar5 = (int)*plVar5 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_60)(plStack_60);
            LOCK();
            piVar2 = (int *)((longlong)plVar1 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar1 + 8))(plVar1);
            }
          }
        }
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar4 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar2 = (int *)((longlong)plVar4 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
        if (plVar7 != (longlong *)0x0) {
          LOCK();
          plVar4 = plVar7 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar7)(plVar7);
            LOCK();
            piVar2 = (int *)((longlong)plVar7 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
      }
    }
    if (local_48 != (longlong *)0x0) {
      (**(code **)(*local_48 + 8))();
    }
  }
  return;
}


=== FUN_1400d74f0 1400d74f0

undefined8 FUN_1400d74f0(undefined8 *param_1,longlong *param_2,undefined8 *param_3)

{
  longlong lVar1;
  
  if ((param_3 == (undefined8 *)0x0) ||
     (((lVar1 = *param_2, lVar1 != DAT_140349030 && (lVar1 != DAT_140349000)) &&
      (lVar1 != DAT_140348f90)))) {
    return 0;
  }
  *param_3 = param_1;
  (**(code **)*param_1)();
  return 1;
}


=== FUN_1400d6c80 1400d6c80

void FUN_1400d6c80(longlong param_1,undefined4 *param_2)

{
  if (param_2 != (undefined4 *)0x0) {
    *param_2 = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x20);
    *(undefined8 *)(param_2 + 2) = *(undefined8 *)(*(longlong *)(param_1 + 8) + 0x28);
  }
  return;
}


=== FUN_1400d7530 1400d7530

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d7530(longlong param_1,undefined4 *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined1 auStack_58 [32];
  undefined4 local_38;
  undefined4 uStack_34;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  undefined8 local_28;
  undefined8 uStack_20;
  ulonglong local_18;
  
  if (param_2 != (undefined4 *)0x0) {
    local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
    local_28 = 0;
    uStack_20 = (longlong *)0x0;
    FUN_1400ad9c0(&local_28);
    lVar6 = local_28;
    FUN_1400accf0(local_28,param_1 + 8);
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x20) = *param_2;
    *(undefined8 *)(*(longlong *)(param_1 + 8) + 0x28) = *(undefined8 *)(param_2 + 2);
    (**(code **)(**(longlong **)(param_1 + 8) + 0x10))(*(longlong **)(param_1 + 8),lVar6 + 0x58);
    plVar7 = uStack_20;
    lVar4 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
    if (uStack_20 != (longlong *)0x0) {
      LOCK();
      *(int *)(uStack_20 + 1) = (int)uStack_20[1] + 1;
      UNLOCK();
    }
    local_38 = (undefined4)local_28;
    uStack_34 = local_28._4_4_;
    uStack_30 = (undefined4)uStack_20;
    uStack_2c = uStack_20._4_4_;
    if (((lVar6 != 0) && (0 < *(int *)(lVar4 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
      *(undefined1 *)(lVar6 + 8) = 1;
      plVar5 = *(longlong **)(lVar4 + 0x30);
      if (plVar5 == *(longlong **)(lVar4 + 0x38)) {
        FUN_140020c00(lVar4 + 0x28,plVar5,&local_38);
      }
      else {
        *plVar5 = 0;
        plVar5[1] = 0;
        if (uStack_20 != (longlong *)0x0) {
          LOCK();
          *(int *)(uStack_20 + 1) = (int)uStack_20[1] + 1;
          UNLOCK();
        }
        *plVar5 = lVar6;
        plVar5[1] = (longlong)uStack_20;
        *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
      }
    }
    plVar5 = (longlong *)CONCAT44(uStack_2c,uStack_30);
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
  }
  return;
}


=== FUN_1400d76b0 1400d76b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d76b0(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  longlong *plVar4;
  code *pcVar5;
  longlong lVar6;
  int iVar7;
  undefined8 *puVar8;
  undefined1 auStack_a8 [32];
  undefined4 local_88;
  longlong *local_78;
  longlong *plStack_70;
  undefined1 local_68 [8];
  longlong *local_60;
  longlong *local_58;
  longlong *plStack_50;
  longlong *local_48;
  ulonglong local_40;
  
  if (param_2 != (longlong *)0x0) {
    local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
    local_48 = (longlong *)0x0;
    iVar7 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348f90,&local_48);
    if (iVar7 != 0) {
      local_58 = (longlong *)0x0;
      iVar7 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140349000,&local_58);
      if (iVar7 == 0) {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
      }
      else {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
        local_58 = (longlong *)0x0;
        plStack_50 = (longlong *)0x0;
        FUN_1400ad9c0(&local_58);
        plVar3 = local_58;
        FUN_1400accf0(local_58,param_1 + 8);
        plVar4 = *(longlong **)(param_1 + 8);
        pcVar5 = *(code **)(*plVar4 + 8);
        puVar8 = (undefined8 *)(**(code **)(*local_48 + 0x40))(local_48,local_68);
        local_88 = 0;
        local_78 = (longlong *)
                   FUN_1402cebe8(*puVar8,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniChartEventBPMChange::RTTI_Type_Descriptor);
        if (local_78 == (longlong *)0x0) {
          local_78 = (longlong *)0x0;
          plStack_70 = (longlong *)0x0;
        }
        else {
          plStack_70 = (longlong *)puVar8[1];
          *puVar8 = 0;
          puVar8[1] = 0;
        }
        plVar2 = plStack_70;
        (*pcVar5)(plVar4,local_78);
        if (plVar2 != (longlong *)0x0) {
          LOCK();
          plVar4 = plVar2 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar2)(plVar2);
            LOCK();
            piVar1 = (int *)((longlong)plVar2 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar2 + 8))(plVar2);
            }
          }
        }
        if (local_60 != (longlong *)0x0) {
          LOCK();
          plVar4 = local_60 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*local_60)(local_60);
            LOCK();
            piVar1 = (int *)((longlong)local_60 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*local_60 + 8))(local_60);
            }
          }
        }
        (**(code **)(**(longlong **)(param_1 + 8) + 0x10))(*(longlong **)(param_1 + 8),plVar3 + 0xb)
        ;
        plVar4 = plStack_50;
        lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
        if (plStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
          UNLOCK();
        }
        local_78 = local_58;
        plStack_70 = plStack_50;
        if (((plVar3 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) &&
           ((char)plVar3[1] == '\0')) {
          *(undefined1 *)(plVar3 + 1) = 1;
          puVar8 = *(undefined8 **)(lVar6 + 0x30);
          if (puVar8 == *(undefined8 **)(lVar6 + 0x38)) {
            FUN_140020c00(lVar6 + 0x28,puVar8,&local_78);
          }
          else {
            *puVar8 = 0;
            puVar8[1] = 0;
            if (plStack_50 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
              UNLOCK();
            }
            *puVar8 = plVar3;
            puVar8[1] = plStack_50;
            *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
          }
        }
        plVar3 = plStack_70;
        if (plStack_70 != (longlong *)0x0) {
          LOCK();
          plVar2 = plStack_70 + 1;
          lVar6 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_70)(plStack_70);
            LOCK();
            piVar1 = (int *)((longlong)plVar3 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar3 + 8))(plVar3);
            }
          }
        }
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar3 = plVar4 + 1;
          lVar6 = *plVar3;
          *(int *)plVar3 = (int)*plVar3 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar1 = (int *)((longlong)plVar4 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
      }
    }
    if (local_48 != (longlong *)0x0) {
      (**(code **)(*local_48 + 8))();
    }
  }
  return;
}


=== FUN_1400d7970 1400d7970

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d7970(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  int iVar8;
  undefined8 *puVar9;
  undefined1 auStack_98 [32];
  undefined4 local_78;
  longlong *local_68;
  longlong *plStack_60;
  longlong *local_58;
  longlong *plStack_50;
  longlong *local_48;
  longlong *local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  if (param_2 != (longlong *)0x0) {
    local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
    local_48 = (longlong *)0x0;
    iVar8 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348f90,&local_48);
    if (iVar8 != 0) {
      local_58 = (longlong *)0x0;
      iVar8 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140349000,&local_58);
      if (iVar8 == 0) {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
      }
      else {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
        local_40 = (longlong *)0x0;
        plStack_38 = (longlong *)0x0;
        puVar9 = (undefined8 *)(**(code **)(*local_48 + 0x40))(local_48,&local_68);
        local_78 = 0;
        local_40 = (longlong *)
                   FUN_1402cebe8(*puVar9,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniChartEventBPMChange::RTTI_Type_Descriptor);
        if (local_40 == (longlong *)0x0) {
          local_40 = (longlong *)0x0;
          plStack_38 = (longlong *)0x0;
        }
        else {
          plStack_38 = (longlong *)puVar9[1];
          *puVar9 = 0;
          puVar9[1] = 0;
        }
        plVar7 = plStack_38;
        plVar4 = local_40;
        if (plStack_60 != (longlong *)0x0) {
          LOCK();
          plVar1 = plStack_60 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_60)(plStack_60);
            LOCK();
            piVar2 = (int *)((longlong)plStack_60 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plStack_60 + 8))(plStack_60);
            }
          }
        }
        local_58 = (longlong *)0x0;
        plStack_50 = (longlong *)0x0;
        FUN_1400ad9c0(&local_58);
        plVar1 = local_58;
        if ((char)local_58[4] == '\0') {
          if (plVar7 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
            UNLOCK();
          }
          local_58[2] = (longlong)plVar4;
          plVar5 = (longlong *)local_58[3];
          local_58[3] = (longlong)plVar7;
          if (plVar5 != (longlong *)0x0) {
            LOCK();
            plVar3 = plVar5 + 1;
            lVar6 = *plVar3;
            *(int *)plVar3 = (int)*plVar3 + -1;
            UNLOCK();
            if ((int)lVar6 == 1) {
              (**(code **)*plVar5)(plVar5);
              LOCK();
              piVar2 = (int *)((longlong)plVar5 + 0xc);
              iVar8 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5);
              }
            }
          }
          (**(code **)(*plVar4 + 0x10))(plVar4,plVar1 + 5);
          *(undefined1 *)(plVar1 + 4) = 1;
        }
        (**(code **)(**(longlong **)(param_1 + 8) + 0x10))(*(longlong **)(param_1 + 8),plVar4);
        (**(code **)(*plVar4 + 0x10))(plVar4,plVar1 + 0xb);
        plVar4 = plStack_50;
        lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
        if (plStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
          UNLOCK();
        }
        local_68 = local_58;
        plStack_60 = plStack_50;
        if ((0 < *(int *)(lVar6 + 0x10)) && ((char)plVar1[1] == '\0')) {
          *(undefined1 *)(plVar1 + 1) = 1;
          puVar9 = *(undefined8 **)(lVar6 + 0x30);
          if (puVar9 == *(undefined8 **)(lVar6 + 0x38)) {
            FUN_140020c00(lVar6 + 0x28,puVar9,&local_68);
          }
          else {
            *puVar9 = 0;
            puVar9[1] = 0;
            if (plStack_50 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
              UNLOCK();
            }
            *puVar9 = plVar1;
            puVar9[1] = plStack_50;
            *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
          }
        }
        plVar1 = plStack_60;
        if (plStack_60 != (longlong *)0x0) {
          LOCK();
          plVar5 = plStack_60 + 1;
          lVar6 = *plVar5;
          *(int *)plVar5 = (int)*plVar5 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_60)(plStack_60);
            LOCK();
            piVar2 = (int *)((longlong)plVar1 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar1 + 8))(plVar1);
            }
          }
        }
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar4 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar2 = (int *)((longlong)plVar4 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
        if (plVar7 != (longlong *)0x0) {
          LOCK();
          plVar4 = plVar7 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar7)(plVar7);
            LOCK();
            piVar2 = (int *)((longlong)plVar7 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
      }
    }
    if (local_48 != (longlong *)0x0) {
      (**(code **)(*local_48 + 8))();
    }
  }
  return;
}


=== FUN_1400d6c40 1400d6c40

undefined8 FUN_1400d6c40(undefined8 *param_1,longlong *param_2,undefined8 *param_3)

{
  longlong lVar1;
  
  if ((param_3 == (undefined8 *)0x0) ||
     (((lVar1 = *param_2, lVar1 != DAT_140349030 && (lVar1 != DAT_140348ff0)) &&
      (lVar1 != DAT_140348f90)))) {
    return 0;
  }
  *param_3 = param_1;
  (**(code **)*param_1)();
  return 1;
}


=== FUN_1400d6ca0 1400d6ca0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d6ca0(longlong param_1,undefined4 *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined1 auStack_58 [32];
  undefined4 local_38;
  undefined4 uStack_34;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  undefined8 local_28;
  undefined8 uStack_20;
  ulonglong local_18;
  
  if (param_2 != (undefined4 *)0x0) {
    local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
    local_28 = 0;
    uStack_20 = (longlong *)0x0;
    FUN_1400ad7e0(&local_28);
    lVar6 = local_28;
    FUN_1400accf0(local_28,param_1 + 8);
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x20) = *param_2;
    *(undefined8 *)(*(longlong *)(param_1 + 8) + 0x28) = *(undefined8 *)(param_2 + 2);
    (**(code **)(**(longlong **)(param_1 + 8) + 0x10))(*(longlong **)(param_1 + 8),lVar6 + 0x58);
    plVar7 = uStack_20;
    lVar4 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
    if (uStack_20 != (longlong *)0x0) {
      LOCK();
      *(int *)(uStack_20 + 1) = (int)uStack_20[1] + 1;
      UNLOCK();
    }
    local_38 = (undefined4)local_28;
    uStack_34 = local_28._4_4_;
    uStack_30 = (undefined4)uStack_20;
    uStack_2c = uStack_20._4_4_;
    if (((lVar6 != 0) && (0 < *(int *)(lVar4 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
      *(undefined1 *)(lVar6 + 8) = 1;
      plVar5 = *(longlong **)(lVar4 + 0x30);
      if (plVar5 == *(longlong **)(lVar4 + 0x38)) {
        FUN_140020c00(lVar4 + 0x28,plVar5,&local_38);
      }
      else {
        *plVar5 = 0;
        plVar5[1] = 0;
        if (uStack_20 != (longlong *)0x0) {
          LOCK();
          *(int *)(uStack_20 + 1) = (int)uStack_20[1] + 1;
          UNLOCK();
        }
        *plVar5 = lVar6;
        plVar5[1] = (longlong)uStack_20;
        *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
      }
    }
    plVar5 = (longlong *)CONCAT44(uStack_2c,uStack_30);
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
  }
  return;
}


=== FUN_1400d6e20 1400d6e20

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d6e20(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  longlong *plVar4;
  code *pcVar5;
  longlong lVar6;
  int iVar7;
  undefined8 *puVar8;
  undefined1 auStack_a8 [32];
  undefined4 local_88;
  longlong *local_78;
  longlong *plStack_70;
  undefined1 local_68 [8];
  longlong *local_60;
  longlong *local_58;
  longlong *plStack_50;
  longlong *local_48;
  ulonglong local_40;
  
  if (param_2 != (longlong *)0x0) {
    local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
    local_48 = (longlong *)0x0;
    iVar7 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348f90,&local_48);
    if (iVar7 != 0) {
      local_58 = (longlong *)0x0;
      iVar7 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348ff0,&local_58);
      if (iVar7 == 0) {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
      }
      else {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
        local_58 = (longlong *)0x0;
        plStack_50 = (longlong *)0x0;
        FUN_1400ad7e0(&local_58);
        plVar3 = local_58;
        FUN_1400accf0(local_58,param_1 + 8);
        plVar4 = *(longlong **)(param_1 + 8);
        pcVar5 = *(code **)(*plVar4 + 8);
        puVar8 = (undefined8 *)(**(code **)(*local_48 + 0x40))(local_48,local_68);
        local_88 = 0;
        local_78 = (longlong *)
                   FUN_1402cebe8(*puVar8,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor);
        if (local_78 == (longlong *)0x0) {
          local_78 = (longlong *)0x0;
          plStack_70 = (longlong *)0x0;
        }
        else {
          plStack_70 = (longlong *)puVar8[1];
          *puVar8 = 0;
          puVar8[1] = 0;
        }
        plVar2 = plStack_70;
        (*pcVar5)(plVar4,local_78);
        if (plVar2 != (longlong *)0x0) {
          LOCK();
          plVar4 = plVar2 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar2)(plVar2);
            LOCK();
            piVar1 = (int *)((longlong)plVar2 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar2 + 8))(plVar2);
            }
          }
        }
        if (local_60 != (longlong *)0x0) {
          LOCK();
          plVar4 = local_60 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*local_60)(local_60);
            LOCK();
            piVar1 = (int *)((longlong)local_60 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*local_60 + 8))(local_60);
            }
          }
        }
        (**(code **)(**(longlong **)(param_1 + 8) + 0x10))(*(longlong **)(param_1 + 8),plVar3 + 0xb)
        ;
        plVar4 = plStack_50;
        lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
        if (plStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
          UNLOCK();
        }
        local_78 = local_58;
        plStack_70 = plStack_50;
        if (((plVar3 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) &&
           ((char)plVar3[1] == '\0')) {
          *(undefined1 *)(plVar3 + 1) = 1;
          puVar8 = *(undefined8 **)(lVar6 + 0x30);
          if (puVar8 == *(undefined8 **)(lVar6 + 0x38)) {
            FUN_140020c00(lVar6 + 0x28,puVar8,&local_78);
          }
          else {
            *puVar8 = 0;
            puVar8[1] = 0;
            if (plStack_50 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
              UNLOCK();
            }
            *puVar8 = plVar3;
            puVar8[1] = plStack_50;
            *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
          }
        }
        plVar3 = plStack_70;
        if (plStack_70 != (longlong *)0x0) {
          LOCK();
          plVar2 = plStack_70 + 1;
          lVar6 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_70)(plStack_70);
            LOCK();
            piVar1 = (int *)((longlong)plVar3 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar3 + 8))(plVar3);
            }
          }
        }
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar3 = plVar4 + 1;
          lVar6 = *plVar3;
          *(int *)plVar3 = (int)*plVar3 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar1 = (int *)((longlong)plVar4 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
      }
    }
    if (local_48 != (longlong *)0x0) {
      (**(code **)(*local_48 + 8))();
    }
  }
  return;
}


=== FUN_1400d70e0 1400d70e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d70e0(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  int iVar8;
  undefined8 *puVar9;
  undefined1 auStack_98 [32];
  undefined4 local_78;
  longlong *local_68;
  longlong *plStack_60;
  longlong *local_58;
  longlong *plStack_50;
  longlong *local_48;
  longlong *local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  if (param_2 != (longlong *)0x0) {
    local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
    local_48 = (longlong *)0x0;
    iVar8 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348f90,&local_48);
    if (iVar8 != 0) {
      local_58 = (longlong *)0x0;
      iVar8 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348ff0,&local_58);
      if (iVar8 == 0) {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
      }
      else {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
        local_40 = (longlong *)0x0;
        plStack_38 = (longlong *)0x0;
        puVar9 = (undefined8 *)(**(code **)(*local_48 + 0x40))(local_48,&local_68);
        local_78 = 0;
        local_40 = (longlong *)
                   FUN_1402cebe8(*puVar9,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor);
        if (local_40 == (longlong *)0x0) {
          local_40 = (longlong *)0x0;
          plStack_38 = (longlong *)0x0;
        }
        else {
          plStack_38 = (longlong *)puVar9[1];
          *puVar9 = 0;
          puVar9[1] = 0;
        }
        plVar7 = plStack_38;
        plVar4 = local_40;
        if (plStack_60 != (longlong *)0x0) {
          LOCK();
          plVar1 = plStack_60 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_60)(plStack_60);
            LOCK();
            piVar2 = (int *)((longlong)plStack_60 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plStack_60 + 8))(plStack_60);
            }
          }
        }
        local_58 = (longlong *)0x0;
        plStack_50 = (longlong *)0x0;
        FUN_1400ad7e0(&local_58);
        plVar1 = local_58;
        if ((char)local_58[4] == '\0') {
          if (plVar7 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
            UNLOCK();
          }
          local_58[2] = (longlong)plVar4;
          plVar5 = (longlong *)local_58[3];
          local_58[3] = (longlong)plVar7;
          if (plVar5 != (longlong *)0x0) {
            LOCK();
            plVar3 = plVar5 + 1;
            lVar6 = *plVar3;
            *(int *)plVar3 = (int)*plVar3 + -1;
            UNLOCK();
            if ((int)lVar6 == 1) {
              (**(code **)*plVar5)(plVar5);
              LOCK();
              piVar2 = (int *)((longlong)plVar5 + 0xc);
              iVar8 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5);
              }
            }
          }
          (**(code **)(*plVar4 + 0x10))(plVar4,plVar1 + 5);
          *(undefined1 *)(plVar1 + 4) = 1;
        }
        (**(code **)(**(longlong **)(param_1 + 8) + 0x10))(*(longlong **)(param_1 + 8),plVar4);
        (**(code **)(*plVar4 + 0x10))(plVar4,plVar1 + 0xb);
        plVar4 = plStack_50;
        lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
        if (plStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
          UNLOCK();
        }
        local_68 = local_58;
        plStack_60 = plStack_50;
        if ((0 < *(int *)(lVar6 + 0x10)) && ((char)plVar1[1] == '\0')) {
          *(undefined1 *)(plVar1 + 1) = 1;
          puVar9 = *(undefined8 **)(lVar6 + 0x30);
          if (puVar9 == *(undefined8 **)(lVar6 + 0x38)) {
            FUN_140020c00(lVar6 + 0x28,puVar9,&local_68);
          }
          else {
            *puVar9 = 0;
            puVar9[1] = 0;
            if (plStack_50 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
              UNLOCK();
            }
            *puVar9 = plVar1;
            puVar9[1] = plStack_50;
            *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
          }
        }
        plVar1 = plStack_60;
        if (plStack_60 != (longlong *)0x0) {
          LOCK();
          plVar5 = plStack_60 + 1;
          lVar6 = *plVar5;
          *(int *)plVar5 = (int)*plVar5 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_60)(plStack_60);
            LOCK();
            piVar2 = (int *)((longlong)plVar1 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar1 + 8))(plVar1);
            }
          }
        }
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar4 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar2 = (int *)((longlong)plVar4 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
        if (plVar7 != (longlong *)0x0) {
          LOCK();
          plVar4 = plVar7 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar7)(plVar7);
            LOCK();
            piVar2 = (int *)((longlong)plVar7 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
      }
    }
    if (local_48 != (longlong *)0x0) {
      (**(code **)(*local_48 + 8))();
    }
  }
  return;
}


=== FUN_1400d6370 1400d6370

undefined8 FUN_1400d6370(undefined8 *param_1,longlong *param_2,undefined8 *param_3)

{
  longlong lVar1;
  
  if ((param_3 == (undefined8 *)0x0) ||
     (((lVar1 = *param_2, lVar1 != DAT_140349030 && (lVar1 != DAT_140349020)) &&
      (lVar1 != DAT_140348f90)))) {
    return 0;
  }
  *param_3 = param_1;
  (**(code **)*param_1)();
  return 1;
}


=== FUN_1400d63c0 1400d63c0

void FUN_1400d63c0(longlong param_1,undefined4 *param_2)

{
  if (param_2 != (undefined4 *)0x0) {
    *param_2 = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x24);
    param_2[1] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x20);
    *(undefined8 *)(param_2 + 2) = *(undefined8 *)(*(longlong *)(param_1 + 8) + 0x28);
  }
  return;
}


=== FUN_1400d63f0 1400d63f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d63f0(longlong param_1,undefined4 *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined1 auStack_58 [32];
  undefined4 local_38;
  undefined4 uStack_34;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  undefined8 local_28;
  undefined8 uStack_20;
  ulonglong local_18;
  
  if (param_2 != (undefined4 *)0x0) {
    local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
    local_28 = 0;
    uStack_20 = (longlong *)0x0;
    FUN_1400ad8d0(&local_28);
    lVar6 = local_28;
    FUN_1400accf0(local_28,param_1 + 8);
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x24) = *param_2;
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x20) = param_2[1];
    *(undefined8 *)(*(longlong *)(param_1 + 8) + 0x28) = *(undefined8 *)(param_2 + 2);
    (**(code **)(**(longlong **)(param_1 + 8) + 0x10))(*(longlong **)(param_1 + 8),lVar6 + 0x58);
    plVar7 = uStack_20;
    lVar4 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
    if (uStack_20 != (longlong *)0x0) {
      LOCK();
      *(int *)(uStack_20 + 1) = (int)uStack_20[1] + 1;
      UNLOCK();
    }
    local_38 = (undefined4)local_28;
    uStack_34 = local_28._4_4_;
    uStack_30 = (undefined4)uStack_20;
    uStack_2c = uStack_20._4_4_;
    if (((lVar6 != 0) && (0 < *(int *)(lVar4 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
      *(undefined1 *)(lVar6 + 8) = 1;
      plVar5 = *(longlong **)(lVar4 + 0x30);
      if (plVar5 == *(longlong **)(lVar4 + 0x38)) {
        FUN_140020c00(lVar4 + 0x28,plVar5,&local_38);
      }
      else {
        *plVar5 = 0;
        plVar5[1] = 0;
        if (uStack_20 != (longlong *)0x0) {
          LOCK();
          *(int *)(uStack_20 + 1) = (int)uStack_20[1] + 1;
          UNLOCK();
        }
        *plVar5 = lVar6;
        plVar5[1] = (longlong)uStack_20;
        *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
      }
    }
    plVar5 = (longlong *)CONCAT44(uStack_2c,uStack_30);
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
  }
  return;
}


=== FUN_1400d6570 1400d6570

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d6570(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  longlong *plVar4;
  code *pcVar5;
  longlong lVar6;
  int iVar7;
  undefined8 *puVar8;
  undefined1 auStack_a8 [32];
  undefined4 local_88;
  longlong *local_78;
  longlong *plStack_70;
  undefined1 local_68 [8];
  longlong *local_60;
  longlong *local_58;
  longlong *plStack_50;
  longlong *local_48;
  ulonglong local_40;
  
  if (param_2 != (longlong *)0x0) {
    local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
    local_48 = (longlong *)0x0;
    iVar7 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348f90,&local_48);
    if (iVar7 != 0) {
      local_58 = (longlong *)0x0;
      iVar7 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140349020,&local_58);
      if (iVar7 == 0) {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
      }
      else {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
        local_58 = (longlong *)0x0;
        plStack_50 = (longlong *)0x0;
        FUN_1400ad8d0(&local_58);
        plVar3 = local_58;
        FUN_1400accf0(local_58,param_1 + 8);
        plVar4 = *(longlong **)(param_1 + 8);
        pcVar5 = *(code **)(*plVar4 + 8);
        puVar8 = (undefined8 *)(**(code **)(*local_48 + 0x40))(local_48,local_68);
        local_88 = 0;
        local_78 = (longlong *)
                   FUN_1402cebe8(*puVar8,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniChartEventTimeline::RTTI_Type_Descriptor);
        if (local_78 == (longlong *)0x0) {
          local_78 = (longlong *)0x0;
          plStack_70 = (longlong *)0x0;
        }
        else {
          plStack_70 = (longlong *)puVar8[1];
          *puVar8 = 0;
          puVar8[1] = 0;
        }
        plVar2 = plStack_70;
        (*pcVar5)(plVar4,local_78);
        if (plVar2 != (longlong *)0x0) {
          LOCK();
          plVar4 = plVar2 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar2)(plVar2);
            LOCK();
            piVar1 = (int *)((longlong)plVar2 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar2 + 8))(plVar2);
            }
          }
        }
        if (local_60 != (longlong *)0x0) {
          LOCK();
          plVar4 = local_60 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*local_60)(local_60);
            LOCK();
            piVar1 = (int *)((longlong)local_60 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*local_60 + 8))(local_60);
            }
          }
        }
        (**(code **)(**(longlong **)(param_1 + 8) + 0x10))(*(longlong **)(param_1 + 8),plVar3 + 0xb)
        ;
        plVar4 = plStack_50;
        lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
        if (plStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
          UNLOCK();
        }
        local_78 = local_58;
        plStack_70 = plStack_50;
        if (((plVar3 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) &&
           ((char)plVar3[1] == '\0')) {
          *(undefined1 *)(plVar3 + 1) = 1;
          puVar8 = *(undefined8 **)(lVar6 + 0x30);
          if (puVar8 == *(undefined8 **)(lVar6 + 0x38)) {
            FUN_140020c00(lVar6 + 0x28,puVar8,&local_78);
          }
          else {
            *puVar8 = 0;
            puVar8[1] = 0;
            if (plStack_50 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
              UNLOCK();
            }
            *puVar8 = plVar3;
            puVar8[1] = plStack_50;
            *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
          }
        }
        plVar3 = plStack_70;
        if (plStack_70 != (longlong *)0x0) {
          LOCK();
          plVar2 = plStack_70 + 1;
          lVar6 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_70)(plStack_70);
            LOCK();
            piVar1 = (int *)((longlong)plVar3 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar3 + 8))(plVar3);
            }
          }
        }
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar3 = plVar4 + 1;
          lVar6 = *plVar3;
          *(int *)plVar3 = (int)*plVar3 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar1 = (int *)((longlong)plVar4 + 0xc);
            iVar7 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar7 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
      }
    }
    if (local_48 != (longlong *)0x0) {
      (**(code **)(*local_48 + 8))();
    }
  }
  return;
}


=== FUN_1400d6830 1400d6830

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d6830(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  int iVar8;
  undefined8 *puVar9;
  undefined1 auStack_98 [32];
  undefined4 local_78;
  longlong *local_68;
  longlong *plStack_60;
  longlong *local_58;
  longlong *plStack_50;
  longlong *local_48;
  longlong *local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  if (param_2 != (longlong *)0x0) {
    local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
    local_48 = (longlong *)0x0;
    iVar8 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348f90,&local_48);
    if (iVar8 != 0) {
      local_58 = (longlong *)0x0;
      iVar8 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140349020,&local_58);
      if (iVar8 == 0) {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
      }
      else {
        if (local_58 != (longlong *)0x0) {
          (**(code **)(*local_58 + 8))();
        }
        local_40 = (longlong *)0x0;
        plStack_38 = (longlong *)0x0;
        puVar9 = (undefined8 *)(**(code **)(*local_48 + 0x40))(local_48,&local_68);
        local_78 = 0;
        local_40 = (longlong *)
                   FUN_1402cebe8(*puVar9,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniChartEventTimeline::RTTI_Type_Descriptor);
        if (local_40 == (longlong *)0x0) {
          local_40 = (longlong *)0x0;
          plStack_38 = (longlong *)0x0;
        }
        else {
          plStack_38 = (longlong *)puVar9[1];
          *puVar9 = 0;
          puVar9[1] = 0;
        }
        plVar7 = plStack_38;
        plVar4 = local_40;
        if (plStack_60 != (longlong *)0x0) {
          LOCK();
          plVar1 = plStack_60 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_60)(plStack_60);
            LOCK();
            piVar2 = (int *)((longlong)plStack_60 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plStack_60 + 8))(plStack_60);
            }
          }
        }
        local_58 = (longlong *)0x0;
        plStack_50 = (longlong *)0x0;
        FUN_1400ad8d0(&local_58);
        plVar1 = local_58;
        if ((char)local_58[4] == '\0') {
          if (plVar7 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
            UNLOCK();
          }
          local_58[2] = (longlong)plVar4;
          plVar5 = (longlong *)local_58[3];
          local_58[3] = (longlong)plVar7;
          if (plVar5 != (longlong *)0x0) {
            LOCK();
            plVar3 = plVar5 + 1;
            lVar6 = *plVar3;
            *(int *)plVar3 = (int)*plVar3 + -1;
            UNLOCK();
            if ((int)lVar6 == 1) {
              (**(code **)*plVar5)(plVar5);
              LOCK();
              piVar2 = (int *)((longlong)plVar5 + 0xc);
              iVar8 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar5 + 8))(plVar5);
              }
            }
          }
          (**(code **)(*plVar4 + 0x10))(plVar4,plVar1 + 5);
          *(undefined1 *)(plVar1 + 4) = 1;
        }
        (**(code **)(**(longlong **)(param_1 + 8) + 0x10))(*(longlong **)(param_1 + 8),plVar4);
        (**(code **)(*plVar4 + 0x10))(plVar4,plVar1 + 0xb);
        plVar4 = plStack_50;
        lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
        if (plStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
          UNLOCK();
        }
        local_68 = local_58;
        plStack_60 = plStack_50;
        if ((0 < *(int *)(lVar6 + 0x10)) && ((char)plVar1[1] == '\0')) {
          *(undefined1 *)(plVar1 + 1) = 1;
          puVar9 = *(undefined8 **)(lVar6 + 0x30);
          if (puVar9 == *(undefined8 **)(lVar6 + 0x38)) {
            FUN_140020c00(lVar6 + 0x28,puVar9,&local_68);
          }
          else {
            *puVar9 = 0;
            puVar9[1] = 0;
            if (plStack_50 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
              UNLOCK();
            }
            *puVar9 = plVar1;
            puVar9[1] = plStack_50;
            *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
          }
        }
        plVar1 = plStack_60;
        if (plStack_60 != (longlong *)0x0) {
          LOCK();
          plVar5 = plStack_60 + 1;
          lVar6 = *plVar5;
          *(int *)plVar5 = (int)*plVar5 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plStack_60)(plStack_60);
            LOCK();
            piVar2 = (int *)((longlong)plVar1 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar1 + 8))(plVar1);
            }
          }
        }
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar4 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar2 = (int *)((longlong)plVar4 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
        if (plVar7 != (longlong *)0x0) {
          LOCK();
          plVar4 = plVar7 + 1;
          lVar6 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar7)(plVar7);
            LOCK();
            piVar2 = (int *)((longlong)plVar7 + 0xc);
            iVar8 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
      }
    }
    if (local_48 != (longlong *)0x0) {
      (**(code **)(*local_48 + 8))();
    }
  }
  return;
}


